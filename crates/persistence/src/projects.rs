use crate::audit::{enqueue_outbox, write_audit, Actor, AuditEntry, OutboxEvent};
use crate::error::{RepoError, RepoResult};
use crate::tenant::begin;
use domain::{OrganizationScope, Permission};
use serde_json::Value;
use sqlx::{PgPool, Row};
use uuid::Uuid;

fn require(actor: &Actor, p: Permission) -> RepoResult<()> {
    match actor {
        Actor::System { .. } => Ok(()),
        Actor::User { role, .. } if role.can(p) => Ok(()),
        _ => Err(RepoError::Forbidden(p.name())),
    }
}

pub async fn create_project(
    pool: &PgPool,
    scope: OrganizationScope,
    actor: &Actor,
    name: &str,
    slug: &str,
    repository_full_name: Option<&str>,
) -> RepoResult<Value> {
    require(actor, Permission::ProjectCreate)?;
    let id = Uuid::now_v7();
    let created_by = match actor {
        Actor::User { id, .. } => Some(*id),
        Actor::System { .. } => None,
    };
    let mut tx = begin(pool, scope).await?;
    let row = sqlx::query(
        "INSERT INTO projects (id, organization_id, name, slug, repository_full_name, created_by) \
         VALUES ($1,$2,$3,$4,$5,$6) \
         RETURNING to_jsonb(projects.*) - 'deleted_at' AS j",
    )
    .bind(id)
    .bind(scope.id())
    .bind(name)
    .bind(slug)
    .bind(repository_full_name)
    .bind(created_by)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| match RepoError::from(e) {
        RepoError::Db(sqlx::Error::Database(d)) if d.code().as_deref() == Some("23514") => {
            RepoError::Validation("name or slug violates constraints".into())
        }
        other => other,
    })?;
    let corr = Uuid::now_v7();
    write_audit(
        &mut tx,
        scope.id(),
        AuditEntry {
            actor,
            action: "project.created",
            subject_type: "project",
            subject_id: Some(id),
            release_id: None,
            before: None,
            after: Some(serde_json::json!({ "name": name, "slug": slug })),
            correlation_id: corr,
        },
    )
    .await?;
    enqueue_outbox(
        &mut tx,
        scope.id(),
        OutboxEvent {
            event_type: "project.created",
            aggregate_type: "project",
            aggregate_id: id,
            payload: serde_json::json!({ "project_id": id }),
            correlation_id: corr,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(row.get("j"))
}

pub async fn list_projects(pool: &PgPool, scope: OrganizationScope) -> RepoResult<Vec<Value>> {
    let mut tx = begin(pool, scope).await?;
    let rows = sqlx::query(
        "SELECT to_jsonb(p) - 'deleted_at' AS j FROM (SELECT id, organization_id, name, slug, description, \
         repository_full_name, default_branch, default_environment, created_at FROM projects \
         WHERE organization_id = $1 AND deleted_at IS NULL ORDER BY created_at DESC LIMIT 200) p",
    )
    .bind(scope.id())
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(rows.into_iter().map(|r| r.get("j")).collect())
}
