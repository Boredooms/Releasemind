//! Audit and outbox writers. Both take the caller's open transaction so a state change,
//! its audit row and its outbox event commit or roll back together.
use crate::error::RepoResult;
use crate::tenant::Tx;
use domain::Role;
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub enum Actor {
    User { id: Uuid, role: Role },
    System { label: &'static str },
}

pub struct AuditEntry<'a> {
    pub actor: &'a Actor,
    pub action: &'a str,
    pub subject_type: &'a str,
    pub subject_id: Option<Uuid>,
    pub release_id: Option<Uuid>,
    pub before: Option<Value>,
    pub after: Option<Value>,
    pub correlation_id: Uuid,
}

pub async fn write_audit(tx: &mut Tx, organization_id: Uuid, e: AuditEntry<'_>) -> RepoResult<()> {
    let (actor_type, actor_id, label): (&str, Option<Uuid>, Option<&str>) = match e.actor {
        Actor::User { id, .. } => ("user", Some(*id), None),
        Actor::System { label } => ("system", None, Some(*label)),
    };
    sqlx::query(
        "INSERT INTO audit_logs (id, organization_id, actor_type, actor_id, actor_label, action, subject_type, \
         subject_id, release_id, result, before, after, correlation_id) \
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,'success',$10,$11,$12)",
    )
    .bind(Uuid::now_v7())
    .bind(organization_id)
    .bind(actor_type)
    .bind(actor_id)
    .bind(label)
    .bind(e.action)
    .bind(e.subject_type)
    .bind(e.subject_id)
    .bind(e.release_id)
    .bind(e.before)
    .bind(e.after)
    .bind(e.correlation_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub struct OutboxEvent<'a> {
    pub event_type: &'a str,
    pub aggregate_type: &'a str,
    pub aggregate_id: Uuid,
    pub payload: Value,
    pub correlation_id: Uuid,
}

pub async fn enqueue_outbox(
    tx: &mut Tx,
    organization_id: Uuid,
    e: OutboxEvent<'_>,
) -> RepoResult<()> {
    sqlx::query(
        "INSERT INTO outbox_events (id, event_type, aggregate_type, aggregate_id, organization_id, payload, correlation_id) \
         VALUES ($1,$2,$3,$4,$5,$6,$7)",
    )
    .bind(Uuid::now_v7())
    .bind(e.event_type)
    .bind(e.aggregate_type)
    .bind(e.aggregate_id)
    .bind(organization_id)
    .bind(e.payload)
    .bind(e.correlation_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}
