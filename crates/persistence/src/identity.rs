//! Users, organisations, memberships. `users` has no RLS; memberships are resolved through a
//! SECURITY DEFINER function because no tenant is bound yet at authentication time.
use crate::audit::{enqueue_outbox, write_audit, Actor, AuditEntry, OutboxEvent};
use crate::error::{RepoError, RepoResult};
use crate::tenant::{begin, begin_unscoped};
use domain::{OrganizationScope, Role};
use serde::Serialize;
use sqlx::{PgPool, Row};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
pub struct UserRow {
    pub id: Uuid,
    pub email: String,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Membership {
    pub organization_id: Uuid,
    pub role: String,
    pub organization_name: String,
    pub organization_slug: String,
}

/// Idempotent: the same Clerk `sub` always maps to one user row.
pub async fn upsert_user(
    pool: &PgPool,
    external_id: &str,
    email: &str,
    name: Option<&str>,
) -> RepoResult<UserRow> {
    let mut tx = begin_unscoped(pool).await?;
    let row = crate::q(
        "INSERT INTO users (id, external_id, email, name, last_seen_at) VALUES ($1,$2,$3,$4,now()) \
         ON CONFLICT (external_id) DO UPDATE SET email = EXCLUDED.email, \
           name = COALESCE(EXCLUDED.name, users.name), last_seen_at = now() \
         RETURNING id, email, name",
    )
    .bind(Uuid::now_v7())
    .bind(external_id)
    .bind(email)
    .bind(name)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(UserRow {
        id: row.get("id"),
        email: row.get("email"),
        name: row.get("name"),
    })
}

pub async fn memberships_for_user(pool: &PgPool, user_id: Uuid) -> RepoResult<Vec<Membership>> {
    let mut tx = begin_unscoped(pool).await?;
    let rows = crate::q("SELECT organization_id, role, organization_name, organization_slug FROM resolve_memberships($1)")
        .bind(user_id)
        .fetch_all(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(rows
        .into_iter()
        .map(|r| Membership {
            organization_id: r.get("organization_id"),
            role: r.get("role"),
            organization_name: r.get("organization_name"),
            organization_slug: r.get("organization_slug"),
        })
        .collect())
}

/// Creates an organisation with the caller as its single owner, audit and outbox in one transaction.
pub async fn create_organization(
    pool: &PgPool,
    user_id: Uuid,
    name: &str,
    slug: &str,
) -> RepoResult<Membership> {
    let org_id = Uuid::now_v7();
    let scope = OrganizationScope::new(org_id);
    let mut tx = begin(pool, scope).await?;
    crate::q("INSERT INTO organizations (id, name, slug, created_by) VALUES ($1,$2,$3,$4)")
        .bind(org_id)
        .bind(name)
        .bind(slug)
        .bind(user_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| match RepoError::from(e) {
            RepoError::Db(sqlx::Error::Database(d)) if d.code().as_deref() == Some("23514") => {
                RepoError::Validation("name or slug violates constraints".into())
            }
            other => other,
        })?;
    crate::q(
        "INSERT INTO memberships (id, organization_id, user_id, role) VALUES ($1,$2,$3,'owner')",
    )
    .bind(Uuid::now_v7())
    .bind(org_id)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    let corr = Uuid::now_v7();
    let actor = Actor::User {
        id: user_id,
        role: Role::Owner,
    };
    write_audit(
        &mut tx,
        org_id,
        AuditEntry {
            actor: &actor,
            action: "organization.created",
            subject_type: "organization",
            subject_id: Some(org_id),
            release_id: None,
            before: None,
            after: Some(serde_json::json!({ "name": name, "slug": slug })),
            correlation_id: corr,
        },
    )
    .await?;
    enqueue_outbox(
        &mut tx,
        org_id,
        OutboxEvent {
            event_type: "organization.created",
            aggregate_type: "organization",
            aggregate_id: org_id,
            payload: serde_json::json!({ "organization_id": org_id }),
            correlation_id: corr,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(Membership {
        organization_id: org_id,
        role: "owner".into(),
        organization_name: name.into(),
        organization_slug: slug.into(),
    })
}
pub async fn find_user(pool: &PgPool, external_id: &str) -> RepoResult<Option<UserRow>> {
    let mut tx = begin_unscoped(pool).await?;
    let row =
        crate::q("SELECT id, email, name FROM users WHERE external_id = $1 AND deleted_at IS NULL")
            .bind(external_id)
            .fetch_optional(&mut *tx)
            .await?;
    tx.commit().await?;
    Ok(row.map(|r| UserRow {
        id: r.get("id"),
        email: r.get("email"),
        name: r.get("name"),
    }))
}
