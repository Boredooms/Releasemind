//! Telemetry API keys, managed by signed-in users. The secret is shown exactly once, at creation.
use crate::error::ApiError;
use crate::extract::{AppState, Tenant};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use persistence::telemetry;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;
use uuid::Uuid;

type S = State<Arc<AppState>>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewKey {
    pub name: String,
}

pub async fn list(
    State(s): S,
    t: Tenant,
    Path(project): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({ "items": telemetry::list_api_keys(&s.pool, t.scope, &t.actor, project).await? }),
    ))
}

pub async fn create(
    State(s): S,
    t: Tenant,
    Path(project): Path<Uuid>,
    Json(b): Json<NewKey>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let name = b.name.trim();
    if !(2..=80).contains(&name.chars().count()) {
        return Err(ApiError::validation("name", "2 to 80 characters"));
    }
    let (meta, full) = telemetry::create_api_key(&s.pool, t.scope, &t.actor, project, name).await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "key": meta, "secret": full, "shown_once": true })),
    ))
}

pub async fn revoke(
    State(s): S,
    t: Tenant,
    Path((project, key)): Path<(Uuid, Uuid)>,
) -> Result<Json<Value>, ApiError> {
    let changed = telemetry::revoke_api_key(&s.pool, t.scope, &t.actor, project, key).await?;
    Ok(Json(json!({ "revoked": true, "changed": changed })))
}
