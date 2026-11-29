//! Telemetry read APIs, service health and the local-only synthetic generator.
use crate::error::ApiError;
use crate::extract::{AppState, Authed, Tenant};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::Utc;
use domain::Permission;
use persistence::telemetry::ApiKeyAuth;
use persistence::telemetry_read::{self, Profile};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;
use uuid::Uuid;

type S = State<Arc<AppState>>;

#[derive(Deserialize)]
pub struct RangeQuery {
    pub range: Option<String>,
}

pub async fn release_telemetry(
    State(s): S,
    t: Tenant,
    Path(id): Path<Uuid>,
    Query(q): Query<RangeQuery>,
) -> Result<Json<Value>, ApiError> {
    t.require(Permission::ReleaseRead)?;
    let range = q.range.unwrap_or_else(|| "stage".into());
    Ok(Json(
        telemetry_read::release_telemetry(&s.pool, t.scope, id, &range, Utc::now()).await?,
    ))
}

pub async fn release_health(
    State(s): S,
    t: Tenant,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    t.require(Permission::ReleaseRead)?;
    Ok(Json(
        telemetry_read::release_health(&s.pool, t.scope, id, Utc::now()).await?,
    ))
}

/// Database, Redis and outbox lag. Authenticated: it reveals queue depth, not tenant data.
pub async fn system_status(State(s): S, _a: Authed) -> Result<Json<Value>, ApiError> {
    let db = persistence::ping(&s.pool).await.is_ok();
    let redis = match &s.redis {
        Some(r) => {
            if r.ping().await.is_ok() {
                "ok"
            } else {
                "unreachable"
            }
        }
        None => "not_configured",
    };
    let outbox = if db {
        telemetry_read::outbox_stats(&s.pool).await.ok()
    } else {
        None
    };
    let lagging = outbox
        .as_ref()
        .and_then(|o| o["oldest_pending_seconds"].as_f64())
        .is_some_and(|secs| secs > 120.0);
    let overall = if !db || redis == "unreachable" {
        "down"
    } else if lagging
        || outbox
            .as_ref()
            .is_some_and(|o| o["dead_letters"].as_i64().unwrap_or(0) > 0)
    {
        "degraded"
    } else {
        "ok"
    };
    Ok(Json(json!({
        "status": overall,
        "database": if db { "ok" } else { "unreachable" },
        "redis": redis,
        "outbox": outbox,
        "ai": if s.ai.is_some() { "configured" } else { "not_configured" },
        "environment": if s.local { "local" } else { "deployed" },
        "checked_at": Utc::now(),
    })))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SyntheticBody {
    pub release_id: Uuid,
    pub profile: String,
}

/// Sends a deterministic labelled profile through the real ingest path. Refused outside local environments.
pub async fn synthetic(
    State(s): S,
    t: Tenant,
    Path(project): Path<Uuid>,
    Json(b): Json<SyntheticBody>,
) -> Result<Json<Value>, ApiError> {
    if !s.local {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "feature.disabled",
            "The synthetic generator only runs when APP_ENV is a local environment.",
        ));
    }
    t.require(Permission::ReleaseCreate)?;
    let profile = Profile::parse(&b.profile)
        .ok_or_else(|| ApiError::validation("profile", "healthy or regression"))?;
    let salt = s.identity_salt.clone().ok_or_else(|| {
        ApiError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "config.missing",
            "TELEMETRY_IDENTITY_SALT is not set.",
        )
    })?;
    // the release must belong to this project in this tenant
    let rel = persistence::releases::get_release(&s.pool, t.scope, b.release_id).await?;
    if rel["project_id"]
        .as_str()
        .and_then(|p| p.parse::<Uuid>().ok())
        != Some(project)
    {
        return Err(ApiError::not_found());
    }
    let auth = ApiKeyAuth {
        key_id: Uuid::nil(),
        organization_id: t.scope.id(),
        project_id: project,
    };
    let r =
        telemetry_read::generate(&s.pool, auth, &salt, b.release_id, profile, Utc::now()).await?;
    Ok(Json(
        json!({ "profile": b.profile, "source": "synthetic", "accepted": r.accepted, "rejected": r.rejected, "duplicates": r.duplicates }),
    ))
}
