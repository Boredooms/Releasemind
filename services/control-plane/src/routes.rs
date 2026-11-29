use crate::error::ApiError;
use crate::extract::{AppState, Authed, Tenant};
use axum::extract::{Path, State};
use axum::http::{header, HeaderName, HeaderValue, Method, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use domain::policy::PolicySnapshot;
use domain::{Command, Permission, Role};
use persistence::releases::NewRelease;
use persistence::{approvals, identity, projects, queries, releases};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::limit::RequestBodyLimitLayer;
use uuid::Uuid;

type S = State<Arc<AppState>>;
type Res<T> = Result<Json<T>, ApiError>;

pub fn router(state: Arc<AppState>, allowed_origins: &[String]) -> Router {
    let origins: Vec<HeaderValue> = allowed_origins
        .iter()
        .filter_map(|o| o.parse().ok())
        .collect();
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            HeaderName::from_static("idempotency-key"),
            HeaderName::from_static("x-organization-id"),
            HeaderName::from_static("x-request-id"),
        ])
        .allow_credentials(false);

    let v1 = Router::new()
        .route("/me", get(me))
        .route("/organizations", get(list_orgs).post(create_org))
        .route("/organizations/{id}", get(get_org).patch(update_org))
        .route("/projects", get(list_projects).post(create_project))
        .route("/releases", get(list_releases).post(create_release))
        .route("/releases/{id}", get(get_release))
        .route("/releases/{id}/timeline", get(timeline))
        .route(
            "/releases/{id}/insights",
            post(crate::insights::release_insight),
        )
        .route(
            "/integrations/github/status",
            get(crate::github_api::status),
        )
        .route("/integrations/github/pulls", get(crate::github_api::pulls))
        .route(
            "/integrations/github/repositories",
            get(crate::github_api::repositories),
        )
        .route("/integrations/github/files", get(crate::ai_changes::files))
        .route(
            "/integrations/github/ai-edit",
            post(crate::ai_changes::ai_edit),
        )
        .route(
            "/integrations/github/pull-requests",
            post(crate::ai_changes::open_pull_request),
        )
        .route(
            "/integrations/github/enrich",
            post(crate::github_api::enrich),
        )
        .route(
            "/projects/{id}/repository",
            axum::routing::put(crate::github_api::set_repository),
        )
        .route(
            "/releases/{id}/changes",
            get(crate::github_api::release_changes),
        )
        .route("/ai/usage", get(crate::insights::usage_overview))
        .route(
            "/projects/{id}/api-keys",
            get(crate::api_keys::list).post(crate::api_keys::create),
        )
        .route(
            "/projects/{id}/api-keys/{key_id}",
            axum::routing::delete(crate::api_keys::revoke),
        )
        .route(
            "/integrations/flagsmith",
            get(crate::connections::flagsmith_status).post(crate::connections::connect_flagsmith),
        )
        .route(
            "/integrations/flagsmith/test",
            post(crate::connections::test_flagsmith),
        )
        .route(
            "/integrations/flagsmith/inventory",
            get(crate::connections::flagsmith_inventory),
        )
        .route(
            "/integrations/{id}",
            axum::routing::delete(crate::connections::disconnect),
        )
        .route(
            "/projects/{id}/flagsmith/provision",
            post(crate::connections::provision),
        )
        .route(
            "/projects/{id}/mapping",
            axum::routing::put(crate::connections::set_mapping),
        )
        .route(
            "/releases/{id}/analyze",
            post(|s, t, p, b| command(s, t, p, b, Command::Analyze, StatusCode::ACCEPTED)),
        )
        .route(
            "/releases/{id}/start",
            post(|s, t, p, b| command(s, t, p, b, Command::Start, StatusCode::ACCEPTED)),
        )
        .route(
            "/releases/{id}/pause",
            post(|s, t, p, b| command(s, t, p, b, Command::OperatorPause, StatusCode::OK)),
        )
        .route(
            "/releases/{id}/resume",
            post(|s, t, p, b| command(s, t, p, b, Command::Resume, StatusCode::OK)),
        )
        .route(
            "/releases/{id}/rollback",
            post(|s, t, p, b| {
                command(
                    s,
                    t,
                    p,
                    b,
                    Command::RollbackAuthorized,
                    StatusCode::ACCEPTED,
                )
            }),
        )
        .route(
            "/releases/{id}/cancel",
            post(|s, t, p, b| command(s, t, p, b, Command::Cancel, StatusCode::OK)),
        )
        .route("/approvals", get(list_approvals))
        .route("/approvals/{id}/notifications", get(approval_notifications))
        .route(
            "/approvals/{id}/approve",
            post(|s, t, p, b| decide(s, t, p, b, true)),
        )
        .route(
            "/approvals/{id}/reject",
            post(|s, t, p, b| decide(s, t, p, b, false)),
        )
        .route("/decisions", get(list_decisions))
        .route("/incidents", get(list_incidents))
        .route("/audit-logs", get(list_audit))
        .route("/integrations", get(list_integrations))
        .route("/dashboard", get(dashboard))
        .route("/system-status", get(crate::telemetry_api::system_status))
        .route(
            "/releases/{id}/telemetry",
            get(crate::telemetry_api::release_telemetry),
        )
        .route(
            "/releases/{id}/health",
            get(crate::telemetry_api::release_health),
        )
        .route(
            "/projects/{id}/synthetic-telemetry",
            post(crate::telemetry_api::synthetic),
        );

    Router::new()
        .merge(api::health_router(state.pool.clone()))
        .nest("/api/v1", v1.with_state(state))
        .layer(RequestBodyLimitLayer::new(256 * 1024))
        .layer(cors)
}

fn mask_email(e: &str) -> String {
    match e.split_once('@') {
        Some((l, d)) => format!("{}***@{}", l.chars().next().unwrap_or('*'), d),
        None => "***".into(),
    }
}

async fn me(State(_): S, a: Authed) -> Res<Value> {
    let orgs: Vec<Value> = a
        .memberships
        .iter()
        .map(|m| {
            let perms = Role::parse(&m.role).map(|r| r.permissions()).unwrap_or_default();
            json!({ "id": m.organization_id, "name": m.organization_name, "slug": m.organization_slug, "role": m.role, "permissions": perms })
        })
        .collect();
    let active = if a.memberships.len() == 1 {
        Some(a.memberships[0].organization_id)
    } else {
        None
    };
    Ok(Json(json!({
        "user": { "id": a.user.id, "email": mask_email(&a.user.email), "name": a.user.name },
        "organizations": orgs,
        "active_organization_id": active,
    })))
}

async fn list_orgs(State(_): S, a: Authed) -> Res<Value> {
    Ok(Json(json!({ "items": a.memberships })))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewOrg {
    name: String,
    slug: String,
}

async fn create_org(
    State(s): S,
    a: Authed,
    Json(b): Json<NewOrg>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let m = identity::create_organization(&s.pool, a.user.id, b.name.trim(), b.slug.trim()).await?;
    Ok((StatusCode::CREATED, Json(json!(m))))
}

async fn approval_notifications(State(s): S, t: Tenant, Path(id): Path<Uuid>) -> Res<Value> {
    t.require(Permission::ReleaseRead)?;
    Ok(Json(
        json!({ "items": persistence::notifications::list_for_approval(&s.pool, t.scope, id).await? }),
    ))
}
async fn get_org(State(s): S, t: Tenant, Path(id): Path<Uuid>) -> Res<Value> {
    // The path must name the tenant the request is bound to; anything else is invisible.
    if id != t.scope.id() {
        return Err(ApiError::not_found());
    }
    Ok(Json(identity::get_organization(&s.pool, t.scope).await?))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OrgSettingsPatch {
    allow_self_approval: Option<bool>,
    /// Extra approval-email recipients (ADR-027), at most 5.
    approval_notification_emails: Option<Vec<String>>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OrgPatch {
    name: Option<String>,
    settings: Option<OrgSettingsPatch>,
}
async fn update_org(
    State(s): S,
    t: Tenant,
    Path(id): Path<Uuid>,
    Json(b): Json<OrgPatch>,
) -> Res<Value> {
    if id != t.scope.id() {
        return Err(ApiError::not_found());
    }
    t.require(Permission::OrgUpdate)?;
    let (allow, emails) = match b.settings {
        Some(x) => (x.allow_self_approval, x.approval_notification_emails),
        None => (None, None),
    };
    let emails: Option<Vec<String>> = emails.map(|v| {
        v.iter()
            .map(|e| e.trim().to_ascii_lowercase())
            .filter(|e| !e.is_empty())
            .collect()
    });
    if emails
        .iter()
        .flatten()
        .any(|e| !integrations::resend::is_plausible_email(e))
    {
        return Err(ApiError::validation(
            "approval_notification_emails",
            "each entry must be an email address",
        ));
    }
    Ok(Json(
        identity::update_organization(
            &s.pool,
            t.scope,
            &t.actor,
            b.name.as_deref().map(str::trim),
            allow,
            emails.as_deref(),
        )
        .await?,
    ))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewProject {
    name: String,
    slug: String,
    repository_full_name: Option<String>,
}

async fn list_projects(State(s): S, t: Tenant) -> Res<Value> {
    t.require(Permission::ProjectRead)?;
    Ok(Json(
        json!({ "items": projects::list_projects(&s.pool, t.scope).await? }),
    ))
}

async fn create_project(
    State(s): S,
    t: Tenant,
    Json(b): Json<NewProject>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let p = projects::create_project(
        &s.pool,
        t.scope,
        &t.actor,
        b.name.trim(),
        b.slug.trim(),
        b.repository_full_name.as_deref(),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(p)))
}

async fn list_releases(State(s): S, t: Tenant) -> Res<Value> {
    t.require(Permission::ReleaseRead)?;
    Ok(Json(
        json!({ "items": releases::list_releases(&s.pool, t.scope).await?, "next_cursor": null, "has_more": false }),
    ))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FlagIn {
    feature_key: String,
    segment_key: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StageIn {
    percentage: u8,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewReleaseBody {
    project_id: Uuid,
    name: String,
    environment: String,
    window_seconds: Option<i32>,
    #[serde(default)]
    flags: Vec<FlagIn>,
    stages: Option<Vec<StageIn>>,
    policy: Option<Value>,
}

async fn create_release(
    State(s): S,
    t: Tenant,
    Json(b): Json<NewReleaseBody>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    t.require(Permission::ReleaseCreate)?;
    // Partial policy bodies are merged over the canonical defaults, then validated as a whole.
    let mut merged = serde_json::to_value(PolicySnapshot::default()).unwrap_or(Value::Null);
    if let (Some(Value::Object(over)), Value::Object(base)) = (b.policy, &mut merged) {
        for (k, v) in over {
            base.insert(k, v);
        }
    }
    let policy: PolicySnapshot = serde_json::from_value(merged).map_err(|_| {
        ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "policy.invalid_threshold",
            "Policy fields are malformed.",
        )
    })?;
    let mut n = NewRelease::with_defaults(b.project_id, b.name.trim(), &b.environment);
    n.policy = policy;
    if let Some(w) = b.window_seconds {
        n.window_seconds = w;
    }
    if let Some(st) = b.stages {
        n.ladder = st.into_iter().map(|s| s.percentage).collect();
    }
    n.flags = b
        .flags
        .into_iter()
        .map(|f| (f.feature_key, f.segment_key))
        .collect();
    let r = releases::create_release(&s.pool, t.scope, &t.actor, n).await?;
    Ok((StatusCode::CREATED, Json(r)))
}

/// Actions the caller may attempt right now, computed from the domain table (the UI never infers them).
fn available_actions(release: &Value, role: Role) -> Vec<&'static str> {
    let Some(status) = release
        .get("status")
        .and_then(Value::as_str)
        .and_then(domain::ReleaseStatus::parse)
    else {
        return vec![];
    };
    let user_commands = [
        ("analyze", Command::Analyze),
        ("start", Command::Start),
        ("pause", Command::OperatorPause),
        ("resume", Command::Resume),
        ("rollback", Command::RollbackAuthorized),
        ("cancel", Command::Cancel),
    ];
    user_commands
        .into_iter()
        .filter(|(_, c)| match domain::transition(status, *c) {
            Ok(o) if !o.no_op => {
                matches!(o.required, domain::Required::Permission(p) if role.can(p))
            }
            _ => false,
        })
        .map(|(n, _)| n)
        .collect()
}

async fn get_release(State(s): S, t: Tenant, Path(id): Path<Uuid>) -> Res<Value> {
    t.require(Permission::ReleaseRead)?;
    let mut r = releases::get_release(&s.pool, t.scope, id).await?;
    let actions = available_actions(&r, t.role);
    if let Value::Object(m) = &mut r {
        m.insert("available_actions".into(), json!(actions));
    }
    Ok(Json(r))
}

async fn timeline(State(s): S, t: Tenant, Path(id): Path<Uuid>) -> Res<Value> {
    t.require(Permission::ReleaseRead)?;
    Ok(Json(
        json!({ "items": releases::release_timeline(&s.pool, t.scope, id).await? }),
    ))
}

#[derive(Deserialize, Default)]
struct ReasonBody {
    reason: Option<String>,
}

async fn command(
    State(s): S,
    t: Tenant,
    Path(id): Path<Uuid>,
    body: Option<Json<ReasonBody>>,
    cmd: Command,
    ok: StatusCode,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let reason = body.and_then(|b| b.0.reason);
    let applied =
        releases::apply_command(&s.pool, t.scope, id, cmd, &t.actor, reason.as_deref()).await?;
    let release = releases::get_release(&s.pool, t.scope, id).await?;
    Ok((
        ok,
        Json(
            json!({ "transition_id": applied.transition_id, "status": "accepted", "no_op": applied.no_op, "release": release }),
        ),
    ))
}

async fn list_approvals(State(s): S, t: Tenant) -> Res<Value> {
    t.require(Permission::ReleaseRead)?;
    Ok(Json(
        json!({ "items": queries::list_approvals(&s.pool, t.scope).await? }),
    ))
}

async fn decide(
    State(s): S,
    t: Tenant,
    Path(id): Path<Uuid>,
    body: Option<Json<ReasonBody>>,
    approve: bool,
) -> Res<Value> {
    let reason = body.and_then(|b| b.0.reason);
    Ok(Json(
        approvals::decide_approval(
            &s.pool,
            t.scope,
            id,
            &t.actor,
            approve,
            reason.as_deref(),
            Utc::now(),
        )
        .await?,
    ))
}

async fn list_decisions(State(s): S, t: Tenant) -> Res<Value> {
    t.require(Permission::ReleaseRead)?;
    Ok(Json(
        json!({ "items": queries::list_decisions(&s.pool, t.scope).await? }),
    ))
}

async fn list_incidents(State(s): S, t: Tenant) -> Res<Value> {
    t.require(Permission::ReleaseRead)?;
    Ok(Json(
        json!({ "items": queries::list_incidents(&s.pool, t.scope).await? }),
    ))
}

async fn list_audit(State(s): S, t: Tenant) -> Res<Value> {
    t.require(Permission::AuditRead)?;
    Ok(Json(
        json!({ "items": queries::list_audit(&s.pool, t.scope).await? }),
    ))
}

async fn list_integrations(State(s): S, t: Tenant) -> Res<Value> {
    t.require(Permission::IntegrationManage)?;
    Ok(Json(
        json!({ "items": queries::list_integrations(&s.pool, t.scope).await? }),
    ))
}

async fn dashboard(State(s): S, t: Tenant) -> Res<Value> {
    t.require(Permission::ReleaseRead)?;
    Ok(Json(queries::dashboard(&s.pool, t.scope).await?))
}
