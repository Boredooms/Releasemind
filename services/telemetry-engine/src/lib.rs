//! Telemetry engine: API-key-authenticated ingest and the window closer.
//!
//! Auth order for every ingest request: bearer key -> constant-shape lookup -> Redis rate limit ->
//! body parse and validation -> idempotent write. A request without a valid key never reaches the database
//! beyond the key lookup, and never reveals whether a prefix exists.

use application::coordination::{Coordination, CoordinationError, RateDecision};
use axum::extract::State;
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use persistence::telemetry::{self, ApiKeyAuth, CloseConfig, IncomingEvent, KeyError};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::PgPool;
use std::sync::Arc;
use std::time::Duration;
use tower_http::limit::RequestBodyLimitLayer;
use uuid::Uuid;

/// Per-key rate limiting. Redis in every real deployment; the trait exists so the fail-closed path is testable.
#[async_trait::async_trait]
pub trait RateLimiter: Send + Sync {
    async fn check(
        &self,
        key: &str,
        limit: u32,
        window_secs: u64,
    ) -> Result<RateDecision, CoordinationError>;
}

#[async_trait::async_trait]
impl RateLimiter for Coordination {
    async fn check(
        &self,
        key: &str,
        limit: u32,
        window_secs: u64,
    ) -> Result<RateDecision, CoordinationError> {
        self.rate_limit(key, limit, window_secs).await
    }
}

pub struct AppState {
    pub pool: PgPool,
    pub limiter: Arc<dyn RateLimiter>,
    pub identity_salt: String,
    pub rate_limit_per_min: u32,
    pub max_batch_events: usize,
}

pub fn router(state: Arc<AppState>) -> Router {
    let ingest = Router::new()
        .route("/events", post(single))
        .route("/batches", post(batch))
        .layer(RequestBodyLimitLayer::new(1024 * 1024))
        .with_state(state.clone());
    Router::new()
        .merge(api::health_router(state.pool.clone()))
        .nest("/api/v1/telemetry", ingest)
}

fn err(status: StatusCode, code: &str, message: &str) -> Response {
    (status, Json(json!({ "error": { "code": code, "message": message, "retryable": status.is_server_error() || status == StatusCode::TOO_MANY_REQUESTS } }))).into_response()
}

/// A small, cheap-to-return rejection; converted to an HTTP response only at the edge.
struct Reject {
    status: StatusCode,
    code: &'static str,
    message: &'static str,
    retry_after: Option<u64>,
}

impl Reject {
    fn new(status: StatusCode, code: &'static str, message: &'static str) -> Self {
        Self {
            status,
            code,
            message,
            retry_after: None,
        }
    }
    fn into_response(self) -> Response {
        let mut r = err(self.status, self.code, self.message);
        if let Some(s) = self.retry_after {
            r.headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from(s));
        }
        r
    }
}

async fn authorize(state: &AppState, headers: &HeaderMap) -> Result<ApiKeyAuth, Reject> {
    let Some(h) = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    else {
        return Err(Reject::new(
            StatusCode::UNAUTHORIZED,
            "telemetry.invalid_key",
            "Missing or invalid API key.",
        ));
    };
    let token = h.strip_prefix("Bearer ").unwrap_or("").trim();
    match telemetry::authenticate(&state.pool, token).await {
        Ok(Ok(auth)) => match state
            .limiter
            .check(&auth.key_id.to_string(), state.rate_limit_per_min, 60)
            .await
        {
            Ok(d) if !d.allowed => {
                let mut r = Reject::new(
                    StatusCode::TOO_MANY_REQUESTS,
                    "rate_limited",
                    "Rate limit exceeded for this key.",
                );
                r.retry_after = Some(d.retry_after_secs);
                Err(r)
            }
            Ok(_) => Ok(auth),
            // Fail closed: without the limiter we cannot honour the per-key limit.
            Err(_) => Err(Reject::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "rate_limiter.unavailable",
                "Rate limiter unavailable. Retry shortly.",
            )),
        },
        Ok(Err(KeyError::Revoked)) => Err(Reject::new(
            StatusCode::UNAUTHORIZED,
            "telemetry.key_revoked",
            "This API key has been revoked.",
        )),
        Ok(Err(KeyError::Invalid)) => Err(Reject::new(
            StatusCode::UNAUTHORIZED,
            "telemetry.invalid_key",
            "Missing or invalid API key.",
        )),
        Err(e) => {
            tracing::error!(error = %e, "api key lookup failed");
            Err(Reject::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "internal.unavailable",
                "Temporarily unavailable.",
            ))
        }
    }
}
#[derive(Deserialize)]
struct RawEvent {
    event_id: Uuid,
    event_type: String,
    #[serde(default)]
    release_id: Option<Uuid>,
    #[serde(default)]
    identity_id: Option<String>,
    #[serde(default)]
    variant: Option<String>,
    #[serde(default)]
    feature_key: Option<String>,
    #[serde(default)]
    latency_ms: Option<i64>,
    success: bool,
    occurred_at: DateTime<Utc>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    attributes: Option<Value>,
}

impl From<RawEvent> for IncomingEvent {
    fn from(r: RawEvent) -> Self {
        Self {
            event_id: r.event_id,
            event_type: r.event_type,
            release_id: r.release_id,
            identity_id: r.identity_id,
            variant: r.variant,
            feature_key: r.feature_key,
            latency_ms: r.latency_ms,
            success: r.success,
            occurred_at: r.occurred_at,
            source: r.source,
            attributes: r.attributes,
        }
    }
}

async fn single(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let auth = match authorize(&s, &headers).await {
        Ok(a) => a,
        Err(r) => return r.into_response(),
    };
    let Ok(raw) = serde_json::from_slice::<RawEvent>(&body) else {
        return err(
            StatusCode::UNPROCESSABLE_ENTITY,
            "telemetry.invalid_schema",
            "Event does not match the v1 contract.",
        );
    };
    run(&s, auth, vec![raw.into()], 1).await
}

async fn batch(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let auth = match authorize(&s, &headers).await {
        Ok(a) => a,
        Err(r) => return r.into_response(),
    };
    let Ok(v) = serde_json::from_slice::<Value>(&body) else {
        return err(
            StatusCode::UNPROCESSABLE_ENTITY,
            "telemetry.invalid_schema",
            "Body is not valid JSON.",
        );
    };
    let Some(items) = v.get("events").and_then(Value::as_array) else {
        return err(
            StatusCode::UNPROCESSABLE_ENTITY,
            "telemetry.invalid_schema",
            "Expected {\"events\": [...]}.",
        );
    };
    if items.is_empty() || items.len() > s.max_batch_events {
        return err(
            StatusCode::UNPROCESSABLE_ENTITY,
            "telemetry.invalid_schema",
            "A batch holds 1 to 500 events.",
        );
    }
    let mut parsed: Vec<Result<IncomingEvent, usize>> = vec![];
    for (i, item) in items.iter().enumerate() {
        parsed.push(
            serde_json::from_value::<RawEvent>(item.clone())
                .map(Into::into)
                .map_err(|_| i),
        );
    }
    let bad_parse = parsed.iter().filter(|p| p.is_err()).count();
    if bad_parse * 2 > items.len() {
        let errors: Vec<Value> = parsed
            .iter()
            .filter_map(|p| p.as_ref().err())
            .map(|i| json!({ "index": i, "code": "telemetry.invalid_schema" }))
            .collect();
        return (StatusCode::UNPROCESSABLE_ENTITY, Json(json!({ "error": { "code": "telemetry.invalid_schema", "message": "More than half of the events are invalid; nothing was accepted.", "details": errors } }))).into_response();
    }
    let events: Vec<IncomingEvent> = parsed
        .iter()
        .filter_map(|p| p.as_ref().ok().cloned())
        .collect();
    run(&s, auth, events, bad_parse).await
}

async fn run(
    s: &AppState,
    auth: ApiKeyAuth,
    events: Vec<IncomingEvent>,
    pre_rejected: usize,
) -> Response {
    match telemetry::ingest(&s.pool, auth, &s.identity_salt, events, Utc::now()).await {
        Ok(r) => {
            let errors: Vec<Value> = r
                .errors
                .iter()
                .map(|(i, c)| json!({ "index": i, "code": c }))
                .collect();
            let mut body = json!({ "accepted": r.accepted, "rejected": r.rejected + pre_rejected, "duplicates": r.duplicates });
            if !errors.is_empty() {
                body["errors"] = Value::Array(errors);
            }
            (StatusCode::ACCEPTED, Json(body)).into_response()
        }
        Err(e) => {
            tracing::error!(error = %e, "telemetry ingest failed");
            err(
                StatusCode::SERVICE_UNAVAILABLE,
                "internal.unavailable",
                "Temporarily unavailable. Retry the batch; ingest is idempotent.",
            )
        }
    }
}

/// One closer pass. Only the Redis lock holder runs it, so replicas never double-close
/// (and a duplicate close is a no-op in the database anyway).
pub async fn closer_tick(
    pool: &PgPool,
    coordination: &Coordination,
    owner: &str,
    production: bool,
) -> Result<usize, String> {
    match coordination
        .try_lock("telemetry-closer", owner, 30_000)
        .await
    {
        Ok(true) => {}
        Ok(false) => return Ok(0),
        Err(e) => return Err(format!("lock: {e}")),
    }
    let now = Utc::now();
    let due = telemetry::due_windows(pool, now, 100)
        .await
        .map_err(|e| e.to_string())?;
    let mut closed = 0;
    for d in due {
        match telemetry::close_window(pool, &d, CloseConfig { production }, Utc::now()).await {
            Ok(telemetry::CloseOutcome::Closed {
                result,
                reason,
                action,
            }) => {
                closed += 1;
                tracing::info!(release = %d.release_id, result, reason, action, "window closed");
            }
            Ok(telemetry::CloseOutcome::Skipped) => {}
            Err(e) => tracing::error!(release = %d.release_id, error = %e, "window close failed"),
        }
    }
    let _ = coordination.unlock("telemetry-closer", owner).await;
    Ok(closed)
}

pub const CLOSER_INTERVAL: Duration = Duration::from_secs(10);
