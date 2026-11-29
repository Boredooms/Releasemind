//! Transactional-outbox relay primitives. The only cross-tenant reads in the system, exposed through
//! SECURITY DEFINER functions (migration 0008) rather than a BYPASSRLS role.
use crate::error::RepoResult;
use crate::tenant::begin_unscoped;
use serde_json::Value;
use sqlx::{PgPool, Row};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Claimed {
    pub id: Uuid,
    pub event_type: String,
    pub organization_id: Uuid,
    pub aggregate_type: String,
    pub aggregate_id: Uuid,
    pub payload: Value,
    pub correlation_id: Uuid,
    pub attempts: i16,
}

#[derive(Debug, PartialEq, Eq)]
pub enum FailOutcome {
    Retry,
    DeadLettered,
}

/// Claims up to `limit` due events for `lease_seconds`; concurrent workers receive disjoint sets.
pub async fn claim(
    pool: &PgPool,
    worker: &str,
    limit: i32,
    lease_seconds: i32,
) -> RepoResult<Vec<Claimed>> {
    let mut tx = begin_unscoped(pool).await?;
    let rows = crate::q("SELECT id, event_type, organization_id, aggregate_type, aggregate_id, payload, correlation_id, attempts FROM outbox_claim($1,$2,$3)")
        .bind(limit)
        .bind(worker)
        .bind(lease_seconds)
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

pub async fn complete(pool: &PgPool, id: Uuid) -> RepoResult<()> {
    let mut tx = begin_unscoped(pool).await?;
    crate::q("SELECT outbox_complete($1)")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn fail(
    pool: &PgPool,
    id: Uuid,
    error: &str,
    max_attempts: i32,
    retry_seconds: i32,
) -> RepoResult<FailOutcome> {
    let mut tx = begin_unscoped(pool).await?;
    let r: String = crate::q("SELECT outbox_fail($1,$2,$3,$4) AS r")
        .bind(id)
        .bind(error)
        .bind(max_attempts)
        .bind(retry_seconds)
        .fetch_one(&mut *tx)
        .await?
        .get("r");
    tx.commit().await?;
    Ok(if r == "dead_lettered" {
        FailOutcome::DeadLettered
    } else {
        FailOutcome::Retry
    })
}
