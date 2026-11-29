//! Read models for list screens. All tenant-scoped; no raw credentials are ever selected.
use crate::error::RepoResult;
use crate::tenant::begin;
use domain::OrganizationScope;
use serde_json::Value;
use sqlx::{PgPool, Row};

async fn rows(pool: &PgPool, scope: OrganizationScope, sql: &str) -> RepoResult<Vec<Value>> {
    let mut tx = begin(pool, scope).await?;
    let r = sqlx::query(sql).fetch_all(&mut *tx).await?;
    tx.commit().await?;
    Ok(r.into_iter().map(|r| r.get("j")).collect())
}

pub async fn list_approvals(pool: &PgPool, scope: OrganizationScope) -> RepoResult<Vec<Value>> {
    rows(
        pool,
        scope,
        "SELECT to_jsonb(x) AS j FROM (SELECT a.id, a.release_id, r.name AS release_name, a.stage_id, a.kind, a.from_percentage, \
         a.to_percentage, a.status, a.requested_by, a.requested_at, a.expires_at, a.decided_by, a.decided_at, a.reason, a.decision_id \
         FROM approvals a JOIN releases r ON r.id = a.release_id ORDER BY a.requested_at DESC LIMIT 200) x",
    )
    .await
}

pub async fn list_decisions(pool: &PgPool, scope: OrganizationScope) -> RepoResult<Vec<Value>> {
    rows(
        pool,
        scope,
        "SELECT to_jsonb(x) AS j FROM (SELECT d.id, d.release_id, r.name AS release_name, d.stage_id, d.window_start, d.window_end, \
         d.result, d.checks, d.sample_count, d.sufficient, d.telemetry_source, d.evaluator_version, d.evaluated_at \
         FROM release_decisions d JOIN releases r ON r.id = d.release_id ORDER BY d.evaluated_at DESC LIMIT 200) x",
    )
    .await
}

pub async fn list_incidents(pool: &PgPool, scope: OrganizationScope) -> RepoResult<Vec<Value>> {
    rows(
        pool,
        scope,
        "SELECT to_jsonb(x) AS j FROM (SELECT id, project_id, release_id, title, severity, status, trigger, trigger_check, \
         observed_value, threshold_value, exposure_at_trigger, summary, opened_at, resolved_at FROM incidents \
         ORDER BY opened_at DESC LIMIT 200) x",
    )
    .await
}

pub async fn list_audit(pool: &PgPool, scope: OrganizationScope) -> RepoResult<Vec<Value>> {
    rows(
        pool,
        scope,
        "SELECT to_jsonb(x) AS j FROM (SELECT id, occurred_at, actor_type, actor_id, actor_label, action, subject_type, \
         subject_id, release_id, result FROM audit_logs ORDER BY occurred_at DESC, id DESC LIMIT 200) x",
    )
    .await
}

pub async fn list_integrations(pool: &PgPool, scope: OrganizationScope) -> RepoResult<Vec<Value>> {
    rows(
        pool,
        scope,
        "SELECT to_jsonb(x) AS j FROM (SELECT id, project_id, provider, status, external_account, external_project_id, \
         external_environment, credential_prefix, last_checked_at, last_error_class FROM integrations \
         WHERE deleted_at IS NULL ORDER BY created_at DESC) x",
    )
    .await
}

pub async fn dashboard(pool: &PgPool, scope: OrganizationScope) -> RepoResult<Value> {
    let mut tx = begin(pool, scope).await?;
    let r = sqlx::query(
        "SELECT jsonb_build_object(\
           'active_releases', (SELECT count(*) FROM releases WHERE status IN ('running','awaiting_approval','paused','rolling_back') AND deleted_at IS NULL), \
           'pending_approvals', (SELECT count(*) FROM approvals WHERE status = 'pending'), \
           'open_incidents', (SELECT count(*) FROM incidents WHERE status IN ('open','investigating','mitigated')), \
           'blocked_decisions_24h', (SELECT count(*) FROM release_decisions WHERE result = 'block' AND evaluated_at > now() - interval '24 hours'), \
           'unknown_decisions_24h', (SELECT count(*) FROM release_decisions WHERE result = 'unknown' AND evaluated_at > now() - interval '24 hours'), \
           'projects', (SELECT count(*) FROM projects WHERE deleted_at IS NULL), \
           'outbox_pending', (SELECT count(*) FROM outbox_events WHERE dispatched_at IS NULL)) AS j",
    )
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(r.get("j"))
}
