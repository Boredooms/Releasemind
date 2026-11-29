use crate::error::ApiError;
use auth::{bearer, ClerkVerifier};
use axum::extract::FromRequestParts;
use axum::http::{header, request::Parts, StatusCode};
use domain::{OrganizationScope, Permission, Role};
use persistence::audit::Actor;
use persistence::identity::{self, Membership, UserRow};
use rm_config::{ControlPlaneConfig, Secret};
use serde::Deserialize;
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

pub struct AppState {
    pub pool: PgPool,
    pub verifier: ClerkVerifier,
    pub clerk_secret: Option<Secret>,
    pub http: reqwest::Client,
    /// None when NVIDIA_API_KEY is not configured.
    pub ai: Option<integrations::nvidia::NvidiaClient>,
    /// Seals provider credentials before they are stored.
    pub secrets: integrations::secrets::SecretBox,
    pub flagsmith_url: String,
    /// Redis for health and coordination; None only in unit-style tests.
    pub redis: Option<application::coordination::Coordination>,
    /// True only when APP_ENV is a local environment (enables the synthetic generator).
    pub local: bool,
    pub identity_salt: Option<String>,
    /// None when GITHUB_APP_ID / GITHUB_PRIVATE_KEY are not configured.
    pub github: Option<Arc<integrations::github::GithubApp>>,
}

impl AppState {
    pub fn from_config(
        cfg: &ControlPlaneConfig,
        pool: PgPool,
    ) -> Result<Self, integrations::secrets::SecretError> {
        Ok(Self {
            secrets: integrations::secrets::SecretBox::from_base64(
                cfg.encryption_key.expose(),
                i16::try_from(cfg.encryption_key_version).unwrap_or(1),
            )?,
            flagsmith_url: cfg.flagsmith_api_url.clone(),
            redis: None,
            local: cfg.common.app_env == rm_config::AppEnv::Development,
            identity_salt: cfg
                .telemetry_identity_salt
                .as_ref()
                .map(|s| s.expose().to_string()),
            github: cfg.github.as_ref().and_then(|g| {
                integrations::github::GithubApp::new(integrations::github::GithubConfig {
                    app_id: g.app_id.clone(),
                    private_key_pem: g.private_key.expose().to_string(),
                    api_url: "https://api.github.com".to_string(),
                    timeout: std::time::Duration::from_secs(15),
                })
                .ok()
                .map(Arc::new)
            }),
            pool,
            verifier: ClerkVerifier::new(
                cfg.clerk_issuer.clone(),
                cfg.clerk_jwks_url.clone(),
                cfg.allowed_origins.clone(),
            ),
            clerk_secret: cfg.clerk_secret_key.clone(),
            ai: cfg.nvidia.as_ref().and_then(|n| {
                integrations::nvidia::NvidiaClient::new(integrations::nvidia::NvidiaConfig {
                    api_url: n.api_url.clone(),
                    api_key: n.api_key.expose().to_string(),
                    model: n.model.clone(),
                    timeout: std::time::Duration::from_secs(60),
                })
                .ok()
            }),
            http: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(5))
                .build()
                .expect("http client"),
        })
    }
}

pub struct Authed {
    pub user: UserRow,
    pub memberships: Vec<Membership>,
}

#[derive(Deserialize)]
struct ClerkUser {
    primary_email_address_id: Option<String>,
    email_addresses: Vec<ClerkEmail>,
    first_name: Option<String>,
    last_name: Option<String>,
}
#[derive(Deserialize)]
struct ClerkEmail {
    id: String,
    email_address: String,
}

/// UNVERIFIED (Verified: 2026-11-29): Clerk Backend API `GET https://api.clerk.com/v1/users/{user_id}`
/// with `Authorization: Bearer <secret key>`; field names per https://clerk.com/docs/reference/backend-api.
async fn fetch_clerk_profile(state: &AppState, sub: &str) -> Option<(String, Option<String>)> {
    let secret = state.clerk_secret.as_ref()?;
    let resp = state
        .http
        .get(format!("https://api.clerk.com/v1/users/{sub}"))
        .bearer_auth(secret.expose())
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        tracing::warn!(status = %resp.status(), "clerk profile lookup failed");
        return None;
    }
    let u: ClerkUser = resp.json().await.ok()?;
    let email = u
        .email_addresses
        .iter()
        .find(|e| Some(&e.id) == u.primary_email_address_id.as_ref())
        .or(u.email_addresses.first())?
        .email_address
        .clone();
    let name = match (u.first_name, u.last_name) {
        (Some(f), Some(l)) => Some(format!("{f} {l}")),
        (Some(f), None) => Some(f),
        (None, Some(l)) => Some(l),
        _ => None,
    };
    Some((email, name))
}

impl FromRequestParts<Arc<AppState>> for Authed {
    type Rejection = ApiError;
    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, ApiError> {
        let h = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok());
        let token = bearer(h)?;
        let claims = state.verifier.verify(token).await?;
        let user = match identity::find_user(&state.pool, &claims.sub).await? {
            Some(u) => u,
            None => {
                // First sign-in: provision exactly once, using a real email from the token or Clerk.
                let (email, name) = match claims.email.clone() {
                    Some(e) => (e, claims.name.clone()),
                    None => fetch_clerk_profile(state, &claims.sub)
                        .await
                        .ok_or_else(|| {
                            let mut e = ApiError::new(
                                StatusCode::SERVICE_UNAVAILABLE,
                                "auth.profile_unavailable",
                                "Could not resolve the user profile.",
                            );
                            e.retryable = true;
                            e
                        })?,
                };
                identity::upsert_user(&state.pool, &claims.sub, &email, name.as_deref()).await?
            }
        };
        let memberships = identity::memberships_for_user(&state.pool, user.id).await?;
        Ok(Authed { user, memberships })
    }
}

/// Authenticated caller bound to one organisation.
pub struct Tenant {
    pub user: UserRow,
    pub scope: OrganizationScope,
    pub role: Role,
    pub actor: Actor,
}

impl Tenant {
    pub fn require(&self, p: Permission) -> Result<(), ApiError> {
        if self.role.can(p) {
            Ok(())
        } else {
            Err(ApiError::forbidden(p.name()))
        }
    }
}

impl FromRequestParts<Arc<AppState>> for Tenant {
    type Rejection = ApiError;
    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, ApiError> {
        let a = Authed::from_request_parts(parts, state).await?;
        let header_org = parts
            .headers
            .get("x-organization-id")
            .and_then(|v| v.to_str().ok());
        let m = match header_org {
            Some(h) => {
                let id: Uuid = h.parse().map_err(|_| ApiError::not_found())?;
                // A header naming an organisation the caller is not in is a 404, never a 403.
                a.memberships
                    .iter()
                    .find(|m| m.organization_id == id)
                    .ok_or_else(ApiError::not_found)?
            }
            None => match a.memberships.as_slice() {
                [only] => only,
                [] => {
                    return Err(ApiError::new(
                        StatusCode::FORBIDDEN,
                        "org.not_member",
                        "Create or join an organisation first.",
                    ))
                }
                _ => {
                    return Err(ApiError::new(
                        StatusCode::BAD_REQUEST,
                        "org.context_required",
                        "Send X-Organization-Id.",
                    ))
                }
            },
        };
        let role = Role::parse(&m.role).ok_or_else(ApiError::not_found)?;
        Ok(Tenant {
            scope: OrganizationScope::new(m.organization_id),
            actor: Actor::User {
                id: a.user.id,
                role,
            },
            user: a.user,
            role,
        })
    }
}
