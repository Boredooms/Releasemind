//! AI release insights and usage. Advisory only (ADR-020): this module reads evidence and returns text.
//! It has no path to any release transition, approval or provider write.

use crate::error::ApiError;
use crate::extract::{AppState, Tenant};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::Utc;
use domain::Permission;
use integrations::nvidia::AiError;
use persistence::ai::{self, UsageRecord};
use serde_json::{json, Value};
use std::sync::Arc;
use uuid::Uuid;

const SYSTEM_PROMPT: &str = "You are an assistant for release operators of a progressive-delivery platform. \
You are given aggregate evidence about one release as JSON. Write a concise operator summary (at most 120 words) of what the evidence shows: \
current verified exposure, whether recent windows passed, blocked or were unknown and why, and what a human should look at next. \
Rules: use only numbers present in the JSON; never invent values; say 'unknown' when evidence is missing or insufficient and never describe it as healthy; \
you cannot approve, advance, pause or roll back anything, so phrase next steps as suggestions for a human. Plain text, no markdown headings.";

pub(crate) fn ai_error(e: &AiError) -> ApiError {
    match e {
        AiError::Unauthorized => ApiError::new(
            StatusCode::BAD_GATEWAY,
            "ai.provider_unauthorized",
            "The AI provider rejected the configured credentials.",
        ),
        AiError::RateLimited { .. } => {
            let mut a = ApiError::new(
                StatusCode::TOO_MANY_REQUESTS,
                "ai.rate_limited",
                "The AI provider is rate limiting requests.",
            );
            a.retryable = true;
            a
        }
        AiError::EmptyOutput => ApiError::new(
            StatusCode::BAD_GATEWAY,
            "ai.empty_output",
            "The model returned no text.",
        ),
        AiError::InvalidResponse(_) => ApiError::new(
            StatusCode::BAD_GATEWAY,
            "ai.invalid_response",
            "The AI provider returned an unexpected response.",
        ),
        AiError::Unavailable(_) | AiError::Timeout | AiError::Transport => {
            let mut a = ApiError::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "ai.unavailable",
                "The AI provider is unavailable.",
            );
            a.retryable = true;
            a
        }
    }
}

pub async fn release_insight(
    State(s): State<Arc<AppState>>,
    t: Tenant,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    t.require(Permission::ReleaseRead)?;
    // Foreign or missing release: 404 before anything else, including before checking AI configuration.
    let facts = ai::release_facts(&s.pool, t.scope, id).await?;
    let Some(client) = &s.ai else {
        return Err(ApiError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "ai.not_configured",
            "AI insights need NVIDIA_API_KEY to be set.",
        ));
    };
    let user = format!(
        "Evidence (JSON):\n{}",
        serde_json::to_string(&facts).unwrap_or_default()
    );
    let model = client.model().to_string();
    // These are reasoning models: the visible answer only appears if the budget outlasts the reasoning.
    // One retry with a larger budget when the first attempt produced no text.
    let attempt = match client.complete(SYSTEM_PROMPT, &user, 2048).await {
        Err(AiError::EmptyOutput) => client.complete(SYSTEM_PROMPT, &user, 6144).await,
        other => other,
    };
    match attempt {
        Ok(c) => {
            let usage = UsageRecord {
                user_id: Some(t.user.id),
                release_id: Some(id),
                purpose: "release_insight",
                model: &c.model,
                prompt_tokens: c.prompt_tokens as i32,
                completion_tokens: c.completion_tokens as i32,
                total_tokens: c.total_tokens as i32,
                latency_ms: c.latency_ms as i32,
                ok: true,
                error_class: None,
            };
            if let Err(e) = ai::record_usage(&s.pool, t.scope, usage).await {
                tracing::error!(error = %e, "could not record ai usage");
            }
            Ok(Json(json!({
                "insight": c.text,
                "ai_generated": true,
                "advisory_only": true,
                "model": c.model,
                "usage": { "prompt_tokens": c.prompt_tokens, "completion_tokens": c.completion_tokens, "total_tokens": c.total_tokens, "latency_ms": c.latency_ms },
                "generated_at": Utc::now(),
                "based_on_decisions": facts["recent_decisions_newest_first"].as_array().map(Vec::len).unwrap_or(0),
            })))
        }
        Err(e) => {
            let usage = UsageRecord {
                user_id: Some(t.user.id),
                release_id: Some(id),
                purpose: "release_insight",
                model: &model,
                prompt_tokens: 0,
                completion_tokens: 0,
                total_tokens: 0,
                latency_ms: 0,
                ok: false,
                error_class: Some(e.class()),
            };
            let _ = ai::record_usage(&s.pool, t.scope, usage).await;
            tracing::warn!(class = e.class(), "ai insight failed");
            Err(ai_error(&e))
        }
    }
}

pub async fn usage_overview(
    State(s): State<Arc<AppState>>,
    t: Tenant,
) -> Result<Json<Value>, ApiError> {
    t.require(Permission::ReleaseRead)?;
    let mut v = ai::usage_summary(&s.pool, t.scope).await?;
    v["configured"] = json!(s.ai.is_some());
    v["model"] = json!(s.ai.as_ref().map(|c| c.model().to_string()));
    Ok(Json(v))
}
