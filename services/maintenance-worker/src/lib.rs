//! Maintenance worker: scheduled, leader-locked housekeeping.
//!
//! Work is selected from PostgreSQL (the source of truth) and coordinated with a short Redis lock so that
//! replicas do not repeat each other. Nothing here depends on Redis for correctness: every task is
//! idempotent in the database.

use application::coordination::Coordination;
use chrono::Utc;
use domain::OrganizationScope;
use persistence::approvals;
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
