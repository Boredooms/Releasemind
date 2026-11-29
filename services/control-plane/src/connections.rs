//! User-facing provider connections. A signed-in user connects Flagsmith with no SQL:
//! the token is verified by a live read before anything is recorded, then stored sealed (AES-256-GCM).

use crate::error::ApiError;
use crate::extract::{AppState, Tenant};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::Utc;
use domain::Permission;
use integrations::flagsmith::{Environment, FlagsmithClient, FlagsmithConfig, ProviderError};
use integrations::secrets::{display_suffix, Sealed};
use persistence::integrations::{self as store, SaveConnection};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;
use uuid::Uuid;

type S = State<Arc<AppState>>;

pub fn provider_error(e: &ProviderError) -> ApiError {
    match e {
        ProviderError::Unauthorized => ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "integration.invalid_credentials",
            "Flagsmith rejected this token.",
        ),
        ProviderError::NotFound => ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "integration.not_found",
            "Flagsmith could not find that resource.",
        ),
        ProviderError::RateLimited { .. } => {
            let mut a = ApiError::new(
                StatusCode::TOO_MANY_REQUESTS,
                "integration.rate_limited",
                "Flagsmith is rate limiting requests.",
            );
            a.retryable = true;
            a
        }
        ProviderError::Unavailable(_) | ProviderError::Timeout | ProviderError::Transport => {
            let mut a = ApiError::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "integration.unreachable",
                "Flagsmith is unreachable.",
            );
            a.retryable = true;
            a
        }
        ProviderError::Conflict => ApiError::new(
            StatusCode::CONFLICT,
            "integration.conflict",
            "Flagsmith reported a conflict. Re-read and retry.",
        ),
        ProviderError::VerificationMismatch { .. } => ApiError::new(
            StatusCode::CONFLICT,
            "integration.verification_failed",
            "Flagsmith did not keep the change; nothing was recorded as applied.",
        ),
        ProviderError::InvalidResponse(m) => {
            tracing::warn!(detail = %m.chars().take(120).collect::<String>(), "flagsmith invalid response");
            ApiError::new(
                StatusCode::BAD_GATEWAY,
                "integration.invalid_response",
                "Flagsmith returned an unexpected response.",
            )
        }
    }
}

fn client(state: &AppState, token: &str) -> Result<FlagsmithClient, ApiError> {
    FlagsmithClient::new(FlagsmithConfig {
        api_url: state.flagsmith_url.clone(),
        organisation_key: token.to_string(),
        timeout: Duration::from_secs(20),
    })
    .map_err(|e| provider_error(&e))
}

#[derive(Deserialize)]
pub struct ProjectQuery {
    pub project_id: Uuid,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConnectBody {
    pub project_id: Uuid,
    pub token: String,
    pub flagsmith_project_id: Option<i64>,
    pub environment: String,
}

pub async fn connect_flagsmith(
    State(s): S,
    t: Tenant,
    Json(b): Json<ConnectBody>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    t.require(Permission::IntegrationManage)?;
    let token = b.token.trim();
    if token.len() < 12 {
        return Err(ApiError::validation(
            "token",
            "must be a Flagsmith organisation API key",
        ));
    }
    if b.environment.trim().is_empty() {
        return Err(ApiError::validation("environment", "is required"));
    }
    // 1. Live verification. Nothing is stored until Flagsmith has answered with this token.
    let fs = client(&s, token)?;
    let projects = fs.list_projects().await.map_err(|e| provider_error(&e))?;
    let project =
        match b.flagsmith_project_id {
            Some(id) => projects.iter().find(|p| p.id == id).ok_or_else(|| {
                ApiError::new(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "integration.project_not_found",
                    "This token cannot see that Flagsmith project.",
                )
            })?,
            None if projects.len() == 1 => &projects[0],
            None => {
                let mut e = ApiError::validation(
                    "flagsmith_project_id",
                    "required when the token can see several projects",
                );
                e.details.extend(projects.iter().map(
                    |p| json!({ "field": "choice", "issue": format!("{} ({})", p.name, p.id) }),
                ));
                return Err(e);
            }
        };
    let envs = fs
        .list_environments(project.id)
        .await
        .map_err(|e| provider_error(&e))?;
    let env: &Environment = envs.iter().find(|e| e.name == b.environment.trim()).ok_or_else(|| {
        let mut e = ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "integration.environment_not_found", "That environment does not exist in the Flagsmith project.");
        e.details = envs.iter().map(|x| json!({ "field": "environment", "issue": format!("available: {}", x.name) })).collect();
        e
    })?;

    // 2. Seal and record. The row id is the AAD, so a reconnect reuses the existing id.
    let id = store::find_id(&s.pool, t.scope, "flagsmith", Some(b.project_id))
        .await?
        .unwrap_or_else(Uuid::now_v7);
    let sealed = s.secrets.seal(id, token).map_err(|_| {
        ApiError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "internal.error",
            "Could not protect the credential.",
        )
    })?;
    let view = store::save_verified(
        &s.pool,
        t.scope,
        &t.actor,
        SaveConnection {
            id,
            provider: "flagsmith",
            project_id: Some(b.project_id),
            external_project_id: Some(project.id.to_string()),
            external_environment: Some(env.name.clone()),
            ciphertext: sealed.ciphertext,
            nonce: sealed.nonce,
            key_version: sealed.key_version,
            credential_prefix: display_suffix(token),
            metadata: json!({ "flagsmith_project_name": project.name, "environment_id": env.id, "use_v2_feature_versioning": env.use_v2_feature_versioning }),
        },
        Utc::now(),
    )
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(
            json!({ "integration": view, "environments": envs.iter().map(|e| e.name.clone()).collect::<Vec<_>>() }),
        ),
    ))
}

pub async fn flagsmith_status(
    State(s): S,
    t: Tenant,
    Query(q): Query<ProjectQuery>,
) -> Result<Json<Value>, ApiError> {
    t.require(Permission::IntegrationManage)?;
    let v = store::get(&s.pool, t.scope, "flagsmith", Some(q.project_id)).await?;
    Ok(Json(json!({ "connected": v.is_some(), "integration": v })))
}

/// Decrypts the stored credential and builds a client. Failure to decrypt is reported, never skipped.
async fn stored_client(
    s: &AppState,
    t: &Tenant,
    project: Uuid,
) -> Result<(FlagsmithClient, store::StoredCredential), ApiError> {
    let cred = store::load_credential(&s.pool, t.scope, "flagsmith", project)
        .await?
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::NOT_FOUND,
                "integration.not_connected",
                "Flagsmith is not connected for this project.",
            )
        })?;
    let token = s
        .secrets
        .open(
            cred.id,
            &Sealed {
                ciphertext: cred.ciphertext.clone(),
                nonce: cred.nonce.clone(),
                key_version: cred.key_version,
            },
        )
        .map_err(|_| {
            ApiError::new(
                StatusCode::CONFLICT,
                "integration.credential_unreadable",
                "The stored credential cannot be decrypted. Reconnect Flagsmith.",
            )
        })?;
    Ok((client(s, &token)?, cred))
}

pub async fn test_flagsmith(
    State(s): S,
    t: Tenant,
    Json(q): Json<ProjectQuery>,
) -> Result<Json<Value>, ApiError> {
    t.require(Permission::IntegrationManage)?;
    let (fs, cred) = stored_client(&s, &t, q.project_id).await?;
    let now = Utc::now();
    let pid: i64 = cred
        .external_project_id
        .as_deref()
        .and_then(|p| p.parse().ok())
        .unwrap_or_default();
    let check = async {
        let projects = fs.list_projects().await?;
        let project = projects
            .into_iter()
            .find(|p| p.id == pid)
            .ok_or(ProviderError::NotFound)?;
        let envs = fs.list_environments(pid).await?;
        let features = fs.list_features(pid).await?;
        let segments = fs.list_segments(pid).await?;
        Ok::<_, ProviderError>((project, envs, features.len(), segments.len()))
    };
    match check.await {
        Ok((project, envs, features, segments)) => {
            store::mark_checked(&s.pool, t.scope, cred.id, None, now).await?;
            let env_ok = envs
                .iter()
                .any(|e| Some(&e.name) == cred.external_environment.as_ref());
            Ok(Json(
                json!({ "ok": env_ok, "status": "connected", "flagsmith_project": project.name, "environment": cred.external_environment, "environment_found": env_ok,
                            "features": features, "segments": segments, "checked_at": now }),
            ))
        }
        Err(e) => {
            let class = match e {
                ProviderError::Unauthorized => "invalid_credentials",
                _ => "unreachable",
            };
            store::mark_checked(&s.pool, t.scope, cred.id, Some(class), now).await?;
            Ok(Json(
                json!({ "ok": false, "status": class, "error_class": e.class(), "checked_at": now }),
            ))
        }
    }
}

pub async fn flagsmith_inventory(
    State(s): S,
    t: Tenant,
    Query(q): Query<ProjectQuery>,
) -> Result<Json<Value>, ApiError> {
    t.require(Permission::ProjectRead)?;
    let (fs, cred) = stored_client(&s, &t, q.project_id).await?;
    let pid: i64 = cred
        .external_project_id
        .as_deref()
        .and_then(|p| p.parse().ok())
        .unwrap_or_default();
    let features = fs
        .list_features(pid)
        .await
        .map_err(|e| provider_error(&e))?;
    let segments = fs
        .list_segments(pid)
        .await
        .map_err(|e| provider_error(&e))?;
    Ok(Json(json!({
        "environment": cred.external_environment,
        "features": features.iter().map(|f| json!({ "id": f.id, "name": f.name, "default_enabled": f.default_enabled })).collect::<Vec<_>>(),
        "segments": segments.iter().map(|g| json!({ "id": g.id, "name": g.name, "split_percentage": g.percentage })).collect::<Vec<_>>(),
    })))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProvisionBody {
    pub feature_key: String,
    pub segment_key: String,
    #[serde(default = "one")]
    pub initial_percentage: u8,
}

fn one() -> u8 {
    1
}

fn key_ok(k: &str) -> bool {
    (2..=64).contains(&k.len())
        && k.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// Ensures the feature, segment and enabled override exist in the connected environment and reads them back.
pub async fn provision(
    State(s): S,
    t: Tenant,
    Path(project): Path<Uuid>,
    Json(b): Json<ProvisionBody>,
) -> Result<Json<Value>, ApiError> {
    t.require(Permission::IntegrationManage)?;
    if !key_ok(&b.feature_key) {
        return Err(ApiError::validation(
            "feature_key",
            "lowercase letters, digits and underscores",
        ));
    }
    if !key_ok(&b.segment_key) {
        return Err(ApiError::validation(
            "segment_key",
            "lowercase letters, digits and underscores",
        ));
    }
    if b.initial_percentage > 100 {
        return Err(ApiError::validation("initial_percentage", "0 to 100"));
    }
    let (fs, cred) = stored_client(&s, &t, project).await?;
    let pid: i64 = cred
        .external_project_id
        .as_deref()
        .and_then(|p| p.parse().ok())
        .unwrap_or_default();
    let envs = fs
        .list_environments(pid)
        .await
        .map_err(|e| provider_error(&e))?;
    let env = envs
        .into_iter()
        .find(|e| Some(&e.name) == cred.external_environment.as_ref())
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::CONFLICT,
                "integration.environment_not_found",
                "The connected environment no longer exists in Flagsmith.",
            )
        })?;
    let r = fs
        .provision(
            pid,
            &env,
            &b.feature_key,
            &b.segment_key,
            b.initial_percentage,
        )
        .await
        .map_err(|e| provider_error(&e))?;
    Ok(Json(json!({
        "verified": r.override_enabled,
        "feature": { "id": r.feature_id, "created": r.feature_created, "key": b.feature_key },
        "segment": { "id": r.segment_id, "created": r.segment_created, "key": b.segment_key, "split_percentage": r.segment_percentage },
        "override": { "created": r.override_created, "enabled": r.override_enabled },
        "environment": env.name,
    })))
}

pub async fn disconnect(
    State(s): S,
    t: Tenant,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    t.require(Permission::IntegrationManage)?;
    let paused = store::disconnect(&s.pool, t.scope, &t.actor, id).await?;
    Ok(Json(
        json!({ "disconnected": true, "paused_releases": paused }),
    ))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MappingBody {
    pub flagsmith_project_id: Option<i64>,
    pub flagsmith_environment: Option<String>,
    pub business_metric: Option<String>,
}

pub async fn set_mapping(
    State(s): S,
    t: Tenant,
    Path(project): Path<Uuid>,
    Json(b): Json<MappingBody>,
) -> Result<Json<Value>, ApiError> {
    let settings = store::set_project_mapping(
        &s.pool,
        t.scope,
        &t.actor,
        project,
        b.flagsmith_project_id,
        b.flagsmith_environment,
        b.business_metric,
    )
    .await?;
    Ok(Json(json!({ "settings": settings })))
}
