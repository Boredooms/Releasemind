//! Maintenance worker: scheduled, leader-locked housekeeping.
//!
//! Work is selected from PostgreSQL (the source of truth) and coordinated with a short Redis lock so that
//! replicas do not repeat each other. Nothing here depends on Redis for correctness: every task is
//! idempotent in the database.

use application::coordination::Coordination;
use chrono::Utc;
use domain::OrganizationScope;
use persistence::{approvals, notifications, outbox};
use sqlx::PgPool;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct SweepReport {
    pub organisations: usize,
    pub approvals_expired: usize,
}

/// Expires approvals past their TTL (default 86 400 s) in every tenant that has any.
pub async fn expire_approvals(pool: &PgPool) -> Result<SweepReport, String> {
    let now = Utc::now();
    let orgs = approvals::orgs_with_expired_approvals(pool, now)
        .await
        .map_err(|e| e.to_string())?;
    let mut report = SweepReport {
        organisations: orgs.len(),
        approvals_expired: 0,
    };
    for org in orgs {
        match approvals::expire_due_approvals(pool, OrganizationScope::new(org), now).await {
            Ok(n) => report.approvals_expired += n,
            Err(e) => tracing::error!(organization = %org, error = %e, "approval expiry failed"),
        }
    }
    Ok(report)
}

/// One scheduler pass. Returns `None` when another replica holds the leader lock.
pub async fn tick(
    pool: &PgPool,
    coordination: &Coordination,
    owner: &str,
) -> Result<Option<SweepReport>, String> {
    match coordination
        .try_lock("maintenance-leader", owner, 25_000)
        .await
    {
        Ok(true) => {}
        Ok(false) => return Ok(None),
        Err(e) => return Err(format!("lock: {e}")),
    }
    let report = expire_approvals(pool).await;
    let _ = coordination.unlock("maintenance-leader", owner).await;
    report.map(Some)
}

/// Approval emails through Resend. Each approval/recipient is sent at most once (database row + Resend
/// idempotency key); transient provider errors leave the outbox event for retry with backoff.
pub struct Notifier {
    pub mail: Option<integrations::resend::ResendClient>,
    pub app_base_url: String,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct NotifyReport {
    pub events: usize,
    pub sent: usize,
    pub failed: usize,
    pub skipped: usize,
    pub delivery_checked: usize,
}

const NOTIFY_LEASE_SECONDS: i32 = 60;
const NOTIFY_MAX_ATTEMPTS: i32 = 8;
const NOTIFY_RETRY_SECONDS: i32 = 30;

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn approval_email(m: &notifications::ApprovalMail, base: &str) -> (String, String, String) {
    let from = m
        .from_percentage
        .map(|p| format!("{p}%"))
        .unwrap_or_else(|| "—".into());
    let to = m
        .to_percentage
        .map(|p| format!("{p}%"))
        .unwrap_or_else(|| "—".into());
    let link = format!(
        "{}/app/approvals/{}",
        base.trim_end_matches('/'),
        m.approval_id
    );
    let subject = format!("Approval needed: {} {from} → {to}", m.release_name);
    let expires = m.expires_at.format("%Y-%m-%d %H:%M UTC");
    let text = format!(
        "{} in {} ({}) passed its guardrails and is waiting to advance from {from} to {to}.\n\nReview the evidence and decide: {link}\n\nThis request expires at {expires}. Approving needs fresh passing evidence.\n",
        m.release_name, m.project_name, m.organization_name
    );
    let html = format!(
        "<p><strong>{}</strong> in {} ({}) passed its guardrails and is waiting to advance from <strong>{from}</strong> to <strong>{to}</strong>.</p>\
         <p><a href=\"{}\">Review the evidence and decide</a></p><p>This request expires at {expires}. Approving needs fresh passing evidence.</p>",
        escape(&m.release_name), escape(&m.project_name), escape(&m.organization_name), escape(&link)
    );
    (subject, html, text)
}

impl Notifier {
    /// Handles claimed `approval.requested` events, then polls Resend for the delivery state of recent sends.
    pub async fn run_once(&self, pool: &PgPool, worker: &str) -> Result<NotifyReport, String> {
        let mut report = NotifyReport::default();
        let events = notifications::claim_filtered(
            pool,
            worker,
            10,
            NOTIFY_LEASE_SECONDS,
            Some(notifications::NOTIFICATION_EVENTS),
            None,
        )
        .await
        .map_err(|e| e.to_string())?;
        report.events = events.len();
        for ev in events {
            let scope = OrganizationScope::new(ev.organization_id);
            // The release-level transition event of the same name carries no approval id; only the
            // approval's own event is mailed.
            let Some(approval_id) = ev.payload["approval_id"]
                .as_str()
                .and_then(|s| s.parse::<uuid::Uuid>().ok())
            else {
                outbox::complete(pool, ev.id)
                    .await
                    .map_err(|e| e.to_string())?;
                continue;
            };
            match self
                .notify_approval(pool, scope, approval_id, &mut report)
                .await
            {
                Ok(()) => outbox::complete(pool, ev.id)
                    .await
                    .map_err(|e| e.to_string())?,
                Err(retry) => {
                    let _ = outbox::fail(
                        pool,
                        ev.id,
                        &retry,
                        NOTIFY_MAX_ATTEMPTS,
                        NOTIFY_RETRY_SECONDS,
                    )
                    .await;
                }
            }
        }
        if let Some(mail) = &self.mail {
            for d in notifications::awaiting_delivery(pool, 20)
                .await
                .map_err(|e| e.to_string())?
            {
                let scope = OrganizationScope::new(d.organization_id);
                match mail.last_event(&d.provider_id).await {
                    Ok(ev) => {
                        notifications::record_delivery(pool, scope, d.id, ev.as_deref())
                            .await
                            .map_err(|e| e.to_string())?;
                        report.delivery_checked += 1;
                    }
                    Err(e) => tracing::warn!(error = %e.class(), "delivery check failed"),
                }
            }
        }
        Ok(report)
    }

    /// `Err` means "retry the event later"; permanent problems are recorded on the attempt and return `Ok`.
    async fn notify_approval(
        &self,
        pool: &PgPool,
        scope: OrganizationScope,
        approval_id: uuid::Uuid,
        report: &mut NotifyReport,
    ) -> Result<(), String> {
        let Some(m) = notifications::approval_mail(pool, scope, approval_id)
            .await
            .map_err(|e| e.to_string())?
        else {
            return Ok(()); // approval gone: nothing to tell anyone
        };
        if m.status != "pending" {
            report.skipped += m.recipients.len();
            return Ok(()); // already decided or expired before we got to it
        }
        let (subject, html, text) = approval_email(&m, &self.app_base_url);
        let mut retry = None;
        for to in &m.recipients {
            let hash = notifications::recipient_hash(to);
            let hint = integrations::resend::mask_email(to);
            let t = notifications::TEMPLATE_APPROVAL_REQUESTED;
            if notifications::already_sent(pool, scope, approval_id, t, &hash)
                .await
                .map_err(|e| e.to_string())?
            {
                report.skipped += 1;
                continue;
            }
            let attempt =
                |status: &'static str, provider_id: Option<String>, error: Option<String>| {
                    let hash = hash.clone();
                    let hint = hint.clone();
                    async move {
                        notifications::record_attempt(
                            pool,
                            scope,
                            notifications::Attempt {
                                approval_id,
                                template: t,
                                recipient_hash: &hash,
                                recipient_hint: &hint,
                                status,
                                provider_id: provider_id.as_deref(),
                                error: error.as_deref(),
                            },
                        )
                        .await
                        .map_err(|e| e.to_string())
                    }
                };
            let Some(mail) = &self.mail else {
                attempt(
                    "failed",
                    None,
                    Some("email.not_configured: RESEND_API_KEY and EMAIL_FROM are required".into()),
                )
                .await?;
                report.failed += 1;
                continue;
            };
            if !integrations::resend::is_plausible_email(to) {
                attempt("suppressed", None, Some("invalid_address".into())).await?;
                report.skipped += 1;
                continue;
            }
            let key = format!("approval:{approval_id}:{t}:{hash}");
            match mail
                .send(&integrations::resend::Email {
                    to,
                    subject: &subject,
                    html: &html,
                    text: &text,
                    idempotency_key: &key,
                })
                .await
            {
                Ok(id) => {
                    attempt("sent", Some(id), None).await?;
                    report.sent += 1;
                }
                Err(e) => {
                    attempt("failed", None, Some(format!("{}: {e}", e.class()))).await?;
                    report.failed += 1;
                    if e.is_retryable() {
                        retry = Some(format!("{}: {e}", e.class()));
                    }
                }
            }
        }
        match retry {
            Some(r) => Err(r),
            None => Ok(()),
        }
    }
}
