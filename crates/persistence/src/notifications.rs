//! Approval notifications: who to email, what was sent, and what the provider says happened.
//!
//! Recipients are the organisation's eligible approvers (`approval:decide`), minus the requester unless the
//! organisation allows self-approval, plus the organisation's configured extra recipients (ADR-027).
//! Only a hash of each address and a masked hint are stored; the plain address is read at send time.
use crate::error::{RepoError, RepoResult};
use crate::outbox::Claimed;
use crate::tenant::{begin, begin_unscoped};
use domain::{OrganizationScope, Permission, Role};
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Row};
use uuid::Uuid;

/// Outbox event types owned by the notifier. The orchestrator never claims these.
pub const NOTIFICATION_EVENTS: &[&str] = &["approval.requested"];
pub const TEMPLATE_APPROVAL_REQUESTED: &str = "approval_requested";
/// Upper bound on extra recipients an organisation may configure.
pub const MAX_EXTRA_RECIPIENTS: usize = 5;

/// Stable identifier of an address without storing it.
pub fn recipient_hash(email: &str) -> String {
    let mut h = Sha256::new();
    h.update(b"releasemind:notify:");
    h.update(email.trim().to_ascii_lowercase().as_bytes());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// Claims events of the given types only (or all except them), with the same lease semantics as `outbox::claim`.
pub async fn claim_filtered(
    pool: &PgPool,
    worker: &str,
    limit: i32,
    lease_seconds: i32,
    include: Option<&[&str]>,
    exclude: Option<&[&str]>,
) -> RepoResult<Vec<Claimed>> {
    let mut tx = begin_unscoped(pool).await?;
    let to_vec =
        |x: Option<&[&str]>| x.map(|s| s.iter().map(|v| v.to_string()).collect::<Vec<_>>());
    let rows = crate::q("SELECT id, event_type, organization_id, aggregate_type, aggregate_id, payload, correlation_id, attempts FROM outbox_claim_filtered($1,$2,$3,$4,$5)")
        .bind(limit)
        .bind(worker)
        .bind(lease_seconds)
        .bind(to_vec(include))
        .bind(to_vec(exclude))
        .fetch_all(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(rows
        .into_iter()
        .map(|r| Claimed {
            id: r.get("id"),
            event_type: r.get("event_type"),
            organization_id: r.get("organization_id"),
            aggregate_type: r.get("aggregate_type"),
            aggregate_id: r.get("aggregate_id"),
            payload: r.get("payload"),
            correlation_id: r.get("correlation_id"),
            attempts: r.get("attempts"),
        })
        .collect())
}

#[derive(Debug, Clone)]
pub struct ApprovalMail {
    pub approval_id: Uuid,
    pub release_id: Uuid,
    pub release_name: String,
    pub project_name: String,
    pub organization_name: String,
    pub from_percentage: Option<i16>,
    pub to_percentage: Option<i16>,
    pub expires_at: chrono::DateTime<chrono::Utc>,
    pub status: String,
    pub recipients: Vec<String>,
}

/// Everything needed to email an approval request, or `None` when the approval no longer exists.
pub async fn approval_mail(
    pool: &PgPool,
    scope: OrganizationScope,
    approval_id: Uuid,
) -> RepoResult<Option<ApprovalMail>> {
    let mut tx = begin(pool, scope).await?;
    let Some(a) = crate::q(
        "SELECT a.id, a.release_id, a.status, a.from_percentage, a.to_percentage, a.expires_at, a.requested_by, \
                r.name AS release_name, p.name AS project_name, o.name AS org_name, \
                COALESCE((o.settings->>'allow_self_approval')::boolean, false) AS allow_self, \
                COALESCE(o.settings->'approval_notification_emails', '[]'::jsonb) AS extra \
         FROM approvals a JOIN releases r ON r.id = a.release_id JOIN projects p ON p.id = r.project_id \
         JOIN organizations o ON o.id = a.organization_id WHERE a.id = $1",
    )
    .bind(approval_id)
    .fetch_optional(&mut *tx)
    .await?
    else {
        tx.commit().await?;
        return Ok(None);
    };
    let requested_by: Uuid = a.get("requested_by");
    let allow_self: bool = a.get("allow_self");
    let members = crate::q("SELECT m.user_id, m.role, u.email FROM memberships m JOIN users u ON u.id = m.user_id WHERE m.organization_id = $1 AND u.deleted_at IS NULL")
        .bind(scope.id())
        .fetch_all(&mut *tx)
        .await?;
    tx.commit().await?;
    let mut recipients: Vec<String> = members
        .iter()
        .filter(|m| {
            Role::parse(&m.get::<String, _>("role"))
                .is_some_and(|r| r.can(Permission::ApprovalDecide))
        })
        .filter(|m| allow_self || m.get::<Uuid, _>("user_id") != requested_by)
        .map(|m| m.get::<String, _>("email"))
        .collect();
    let extra: Value = a.get("extra");
    for e in extra
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        recipients.push(e.to_string());
    }
    let mut seen = std::collections::HashSet::new();
    recipients.retain(|e| seen.insert(e.trim().to_ascii_lowercase()));
    Ok(Some(ApprovalMail {
        approval_id,
        release_id: a.get("release_id"),
        release_name: a.get("release_name"),
        project_name: a.get("project_name"),
        organization_name: a.get("org_name"),
        from_percentage: a.get("from_percentage"),
        to_percentage: a.get("to_percentage"),
        expires_at: a.get("expires_at"),
        status: a.get("status"),
        recipients,
    }))
}

/// True when this approval/template/recipient was already accepted by the provider (no second send).
pub async fn already_sent(
    pool: &PgPool,
    scope: OrganizationScope,
    approval_id: Uuid,
    template: &str,
    hash: &str,
) -> RepoResult<bool> {
    let mut tx = begin(pool, scope).await?;
    let r = crate::q("SELECT 1 FROM notification_attempts WHERE approval_id = $1 AND template = $2 AND recipient_hash = $3 AND status IN ('sent','suppressed')")
        .bind(approval_id)
        .bind(template)
        .bind(hash)
        .fetch_optional(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(r.is_some())
}

pub struct Attempt<'a> {
    pub approval_id: Uuid,
    pub template: &'a str,
    pub recipient_hash: &'a str,
    pub recipient_hint: &'a str,
    /// `sent`, `failed` or `suppressed`.
    pub status: &'a str,
    pub provider_id: Option<&'a str>,
    pub error: Option<&'a str>,
}

/// Records one send outcome; repeated attempts update the same row and count up.
pub async fn record_attempt(
    pool: &PgPool,
    scope: OrganizationScope,
    a: Attempt<'_>,
) -> RepoResult<()> {
    if !matches!(a.status, "sent" | "failed" | "suppressed") {
        return Err(RepoError::Validation(
            "validation.failed: unknown notification status".into(),
        ));
    }
    let mut tx = begin(pool, scope).await?;
    crate::q(
        "INSERT INTO notification_attempts (id, organization_id, approval_id, template, recipient_hash, recipient_hint, status, provider_id, error) \
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,left($9,500)) \
         ON CONFLICT (approval_id, template, recipient_hash) DO UPDATE SET status = EXCLUDED.status, provider_id = COALESCE(EXCLUDED.provider_id, notification_attempts.provider_id), \
           error = EXCLUDED.error, attempts = notification_attempts.attempts + 1, attempted_at = now(), updated_at = now()",
    )
    .bind(Uuid::now_v7())
    .bind(scope.id())
    .bind(a.approval_id)
    .bind(a.template)
    .bind(a.recipient_hash)
    .bind(a.recipient_hint)
    .bind(a.status)
    .bind(a.provider_id)
    .bind(a.error)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

#[derive(Debug, Clone)]
pub struct AwaitingDelivery {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub provider_id: String,
}

pub async fn awaiting_delivery(pool: &PgPool, limit: i32) -> RepoResult<Vec<AwaitingDelivery>> {
    let mut tx = begin_unscoped(pool).await?;
    let rows = crate::q(
        "SELECT id, organization_id, provider_id FROM notifications_awaiting_delivery($1)",
    )
    .bind(limit)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(rows
        .into_iter()
        .map(|r| AwaitingDelivery {
            id: r.get("id"),
            organization_id: r.get("organization_id"),
            provider_id: r.get("provider_id"),
        })
        .collect())
}

/// Stores the provider's latest delivery event (`delivered`, `bounced`, …) or just the check time when none yet.
pub async fn record_delivery(
    pool: &PgPool,
    scope: OrganizationScope,
    id: Uuid,
    last_event: Option<&str>,
) -> RepoResult<()> {
    let mut tx = begin(pool, scope).await?;
    crate::q("UPDATE notification_attempts SET delivery_status = COALESCE($2, delivery_status), delivery_checked_at = now(), updated_at = now() WHERE id = $1")
        .bind(id)
        .bind(last_event.map(|s| s.chars().take(40).collect::<String>()))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

/// What the UI shows for an approval: one row per recipient, hint only.
pub async fn list_for_approval(
    pool: &PgPool,
    scope: OrganizationScope,
    approval_id: Uuid,
) -> RepoResult<Vec<Value>> {
    let mut tx = begin(pool, scope).await?;
    crate::q("SELECT 1 FROM approvals WHERE id = $1")
        .bind(approval_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(RepoError::NotFound)?;
    let rows = crate::q(
        "SELECT to_jsonb(x) AS j FROM (SELECT id, template, recipient_hint, status, delivery_status, attempts, error, attempted_at, delivery_checked_at \
         FROM notification_attempts WHERE approval_id = $1 ORDER BY attempted_at) x",
    )
    .bind(approval_id)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(rows.into_iter().map(|r| r.get("j")).collect())
}
