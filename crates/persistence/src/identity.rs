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

/// The tenant's own organisation, with the settings the UI may show. Never another tenant's.
pub async fn get_organization(
    pool: &PgPool,
    scope: OrganizationScope,
) -> RepoResult<serde_json::Value> {
    let mut tx = begin(pool, scope).await?;
    let r = crate::q("SELECT jsonb_build_object('id', id, 'name', name, 'slug', slug, 'plan', plan, \
             'settings', jsonb_build_object('allow_self_approval', COALESCE((settings->>'allow_self_approval')::boolean, false), \
               'approval_notification_emails', COALESCE(settings->'approval_notification_emails', '[]'::jsonb)), \
             'created_at', created_at) AS j FROM organizations WHERE id = $1 AND deleted_at IS NULL")
        .bind(scope.id())
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(RepoError::NotFound)?;
    tx.commit().await?;
    Ok(r.get("j"))
}

/// Renames the organisation and/or toggles `allow_self_approval`. Owner/admin only (`org:update`), audited.
pub async fn update_organization(
    pool: &PgPool,
    scope: OrganizationScope,
    actor: &Actor,
    name: Option<&str>,
    allow_self_approval: Option<bool>,
    notification_emails: Option<&[String]>,
) -> RepoResult<serde_json::Value> {
    if let Actor::User { role, .. } = actor {
        if !role.can(domain::Permission::OrgUpdate) {
            return Err(RepoError::Forbidden("org:update"));
        }
    }
    if let Some(n) = name {
        if !(2..=120).contains(&n.chars().count()) {
            return Err(RepoError::Validation(
                "validation.failed: name must be 2 to 120 characters".into(),
            ));
        }
    }
    if notification_emails.is_some_and(|e| e.len() > crate::notifications::MAX_EXTRA_RECIPIENTS) {
        return Err(RepoError::Validation(
            "validation.failed: at most 5 notification recipients".into(),
        ));
    }
    let mut tx = begin(pool, scope).await?;
    let before: serde_json::Value = crate::q("SELECT jsonb_build_object('name', name, 'allow_self_approval', COALESCE((settings->>'allow_self_approval')::boolean, false), 'approval_notification_emails', jsonb_array_length(COALESCE(settings->'approval_notification_emails', '[]'::jsonb))) AS j FROM organizations WHERE id = $1 AND deleted_at IS NULL FOR UPDATE")
        .bind(scope.id())
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(RepoError::NotFound)?
        .get("j");
    crate::q("UPDATE organizations SET name = COALESCE($2, name), \
              settings = (CASE WHEN $3::boolean IS NULL THEN settings ELSE settings || jsonb_build_object('allow_self_approval', $3::boolean) END) \
                         || (CASE WHEN $4::jsonb IS NULL THEN '{}'::jsonb ELSE jsonb_build_object('approval_notification_emails', $4::jsonb) END) \
              WHERE id = $1")
        .bind(scope.id())
        .bind(name)
        .bind(allow_self_approval)
        .bind(notification_emails.map(|e| serde_json::json!(e)))
        .execute(&mut *tx)
        .await?;
    write_audit(
        &mut tx,
        scope.id(),
        AuditEntry {
            actor,
            action: "organization.updated",
            subject_type: "organization",
            subject_id: Some(scope.id()),
            release_id: None,
            before: Some(before),
            after: Some(
                serde_json::json!({ "name": name, "allow_self_approval": allow_self_approval }),
            ),
            correlation_id: Uuid::now_v7(),
        },
    )
    .await?;
    tx.commit().await?;
    get_organization(pool, scope).await
}
