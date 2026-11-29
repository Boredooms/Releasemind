//! AI metering and the evidence the model is allowed to see.
//!
//! The model is advisory (ADR-020). It receives aggregates only: release name, status, thresholds and
//! decision results. No identities, no event rows, no credentials, no free text from users.
use crate::error::{RepoError, RepoResult};
use crate::tenant::begin;
use domain::OrganizationScope;
use serde_json::{json, Value};
use sqlx::{PgPool, Row};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct UsageRecord<'a> {
    pub user_id: Option<Uuid>,
    pub release_id: Option<Uuid>,
    pub purpose: &'a str,
    pub model: &'a str,
    pub prompt_tokens: i32,
    pub completion_tokens: i32,
    pub total_tokens: i32,
    pub latency_ms: i32,
    pub ok: bool,
    pub error_class: Option<&'a str>,
}

pub async fn record_usage(
    pool: &PgPool,
    scope: OrganizationScope,
    u: UsageRecord<'_>,
) -> RepoResult<()> {
    let mut tx = begin(pool, scope).await?;
    crate::q(
        "INSERT INTO ai_usage (id, organization_id, release_id, user_id, purpose, model, prompt_tokens, completion_tokens, total_tokens, latency_ms, status, error_class) \
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12)",
    )
    .bind(Uuid::now_v7())
    .bind(scope.id())
    .bind(u.release_id)
    .bind(u.user_id)
    .bind(u.purpose)
    .bind(u.model)
    .bind(u.prompt_tokens)
    .bind(u.completion_tokens)
    .bind(u.total_tokens)
    .bind(u.latency_ms)
    .bind(if u.ok { "ok" } else { "error" })
    .bind(u.error_class)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Totals, per-model and per-day usage for the organisation.
pub async fn usage_summary(pool: &PgPool, scope: OrganizationScope) -> RepoResult<Value> {
    let mut tx = begin(pool, scope).await?;
    let row = crate::q(
        "SELECT jsonb_build_object(\
           'calls', count(*), \
           'errors', count(*) FILTER (WHERE status = 'error'), \
           'prompt_tokens', COALESCE(sum(prompt_tokens),0), \
           'completion_tokens', COALESCE(sum(completion_tokens),0), \
           'total_tokens', COALESCE(sum(total_tokens),0), \
           'avg_latency_ms', COALESCE(round(avg(latency_ms) FILTER (WHERE status = 'ok')),0), \
           'by_model', COALESCE((SELECT jsonb_agg(m) FROM (SELECT model, count(*) AS calls, sum(total_tokens) AS total_tokens FROM ai_usage GROUP BY model ORDER BY count(*) DESC) m), '[]'::jsonb), \
           'by_day', COALESCE((SELECT jsonb_agg(d ORDER BY d.day) FROM (SELECT date_trunc('day', created_at)::date::text AS day, count(*) AS calls, sum(total_tokens) AS total_tokens FROM ai_usage WHERE created_at > now() - interval '14 days' GROUP BY 1) d), '[]'::jsonb)\
         ) AS j FROM ai_usage",
    )
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row.get("j"))
}

/// The aggregate evidence for one release. `NotFound` for another tenant's release.
pub async fn release_facts(
    pool: &PgPool,
    scope: OrganizationScope,
    release_id: Uuid,
) -> RepoResult<Value> {
    let mut tx = begin(pool, scope).await?;
    let rel = crate::q(
        "SELECT name, environment, status, current_percentage, target_percentage, risk_level, policy_snapshot, window_seconds FROM releases WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(release_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(RepoError::NotFound)?;
    let decisions = crate::q(
        "SELECT result, sample_count, sufficient, telemetry_source, window_end, checks FROM release_decisions WHERE release_id = $1 ORDER BY window_end DESC LIMIT 10",
    )
    .bind(release_id)
    .fetch_all(&mut *tx)
    .await?;
    let incidents: i64 = crate::q(
        "SELECT count(*) AS c FROM incidents WHERE release_id = $1 AND status <> 'resolved'",
    )
    .bind(release_id)
    .fetch_one(&mut *tx)
    .await?
    .get("c");
    let pending: i64 = crate::q(
        "SELECT count(*) AS c FROM approvals WHERE release_id = $1 AND status = 'pending'",
    )
    .bind(release_id)
    .fetch_one(&mut *tx)
    .await?
    .get("c");
    tx.commit().await?;
    let policy: Value = rel.get("policy_snapshot");
    Ok(json!({
        "release": {
            "name": rel.get::<String, _>("name"),
            "environment": rel.get::<String, _>("environment"),
            "status": rel.get::<String, _>("status"),
            "verified_exposure_percent": rel.get::<Option<i16>, _>("current_percentage"),
            "target_percent": rel.get::<Option<i16>, _>("target_percentage"),
            "risk_level": rel.get::<Option<String>, _>("risk_level"),
            "window_seconds": rel.get::<i32, _>("window_seconds"),
        },
        "thresholds": {
            "max_payment_failure_rate_percent": policy.get("max_payment_failure_rate"),
            "max_error_rate_percent": policy.get("max_error_rate"),
            "max_p95_latency_ms": policy.get("max_p95_latency_ms"),
            "minimum_sample_count": policy.get("minimum_sample_count"),
        },
        "open_incidents": incidents,
        "pending_approvals": pending,
        "recent_decisions_newest_first": decisions.iter().map(|d| json!({
            "result": d.get::<String, _>("result"),
            "samples": d.get::<i32, _>("sample_count"),
            "sufficient": d.get::<bool, _>("sufficient"),
            "source": d.get::<String, _>("telemetry_source"),
            "checks": d.get::<Value, _>("checks"),
        })).collect::<Vec<_>>(),
    }))
}
