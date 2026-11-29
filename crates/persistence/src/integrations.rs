//! Provider connections (`integrations`). Credentials arrive here already sealed (AES-256-GCM, AAD = row id);
//! this module never sees a plaintext token and never returns ciphertext to API callers.
use crate::audit::{enqueue_outbox, write_audit, Actor, AuditEntry, OutboxEvent};
use crate::error::{RepoError, RepoResult};
use crate::releases::apply_command_tx;
use crate::tenant::begin;
use chrono::{DateTime, Utc};
use domain::{Command, OrganizationScope, Permission};
use serde::Serialize;
use serde_json::{json, Value};
use sqlx::{PgPool, Row};
use uuid::Uuid;

fn require(actor: &Actor, p: Permission) -> RepoResult<()> {
    match actor {
        Actor::System { .. } => Ok(()),
        Actor::User { role, .. } if role.can(p) => Ok(()),
        _ => Err(RepoError::Forbidden(p.name())),
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct IntegrationView {
    pub id: Uuid,
    pub provider: String,
    pub project_id: Option<Uuid>,
    pub status: String,
    pub external_project_id: Option<String>,
    pub external_environment: Option<String>,
    pub credential_prefix: Option<String>,
    pub last_checked_at: Option<DateTime<Utc>>,
    pub last_error_class: Option<String>,
    pub metadata: Value,
}

/// A sealed credential and the identifiers needed to use it.
#[derive(Debug, Clone)]
pub struct StoredCredential {
    pub id: Uuid,
    pub ciphertext: Vec<u8>,
    pub nonce: Vec<u8>,
    pub key_version: i16,
    pub external_project_id: Option<String>,
    pub external_environment: Option<String>,
    pub metadata: Value,
}

const VIEW_COLS: &str = "id, provider, project_id, status, external_project_id, external_environment, credential_prefix, last_checked_at, last_error_class, metadata";

fn view(r: &sqlx::postgres::PgRow) -> IntegrationView {
    IntegrationView {
        id: r.get("id"),
        provider: r.get("provider"),
        project_id: r.get("project_id"),
        status: r.get("status"),
        external_project_id: r.get("external_project_id"),
        external_environment: r.get("external_environment"),
        credential_prefix: r.get("credential_prefix"),
        last_checked_at: r.get("last_checked_at"),
        last_error_class: r.get("last_error_class"),
        metadata: r.get("metadata"),
    }
}

pub async fn find_id(
    pool: &PgPool,
    scope: OrganizationScope,
    provider: &str,
    project_id: Option<Uuid>,
) -> RepoResult<Option<Uuid>> {
    let mut tx = begin(pool, scope).await?;
    let row = crate::q("SELECT id FROM integrations WHERE provider = $1 AND project_id IS NOT DISTINCT FROM $2 AND deleted_at IS NULL")
        .bind(provider)
        .bind(project_id)
        .fetch_optional(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(row.map(|r| r.get("id")))
}

pub async fn get(
    pool: &PgPool,
    scope: OrganizationScope,
    provider: &str,
    project_id: Option<Uuid>,
) -> RepoResult<Option<IntegrationView>> {
    let mut tx = begin(pool, scope).await?;
    let row = crate::q(&format!("SELECT {VIEW_COLS} FROM integrations WHERE provider = $1 AND project_id IS NOT DISTINCT FROM $2 AND deleted_at IS NULL"))
        .bind(provider)
        .bind(project_id)
        .fetch_optional(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(row.as_ref().map(view))
}

pub struct SaveConnection<'a> {
    /// Existing row id when reconnecting (the AAD must match), otherwise a fresh id.
    pub id: Uuid,
    pub provider: &'a str,
    pub project_id: Option<Uuid>,
    pub external_project_id: Option<String>,
    pub external_environment: Option<String>,
    pub ciphertext: Vec<u8>,
    pub nonce: Vec<u8>,
    pub key_version: i16,
    pub credential_prefix: Option<String>,
    pub metadata: Value,
}

/// Records a connection that the caller has already verified with a live provider read.
pub async fn save_verified(
    pool: &PgPool,
    scope: OrganizationScope,
    actor: &Actor,
    c: SaveConnection<'_>,
    now: DateTime<Utc>,
) -> RepoResult<IntegrationView> {
    require(actor, Permission::IntegrationManage)?;
    let created_by = match actor {
        Actor::User { id, .. } => Some(*id),
        Actor::System { .. } => None,
    };
    let mut tx = begin(pool, scope).await?;
    if let Some(p) = c.project_id {
        crate::q("SELECT 1 FROM projects WHERE id = $1 AND deleted_at IS NULL")
            .bind(p)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(RepoError::NotFound)?;
    }
    let existed = crate::q("SELECT id FROM integrations WHERE id = $1 AND deleted_at IS NULL")
        .bind(c.id)
        .fetch_optional(&mut *tx)
        .await?
        .is_some();
    if existed {
        crate::q(
            "UPDATE integrations SET status = 'connected', external_project_id = $2, external_environment = $3, credential_ciphertext = $4, credential_nonce = $5, \
             credential_key_version = $6, credential_prefix = $7, metadata = $8, last_checked_at = $9, last_error = NULL, last_error_class = NULL WHERE id = $1",
        )
        .bind(c.id)
        .bind(&c.external_project_id)
        .bind(&c.external_environment)
        .bind(&c.ciphertext)
        .bind(&c.nonce)
        .bind(c.key_version)
        .bind(&c.credential_prefix)
        .bind(&c.metadata)
        .bind(now)
        .execute(&mut *tx)
        .await?;
    } else {
        crate::q(
            "INSERT INTO integrations (id, organization_id, project_id, provider, status, external_project_id, external_environment, credential_ciphertext, \
             credential_nonce, credential_key_version, credential_prefix, metadata, last_checked_at, created_by) VALUES ($1,$2,$3,$4,'connected',$5,$6,$7,$8,$9,$10,$11,$12,$13)",
        )
        .bind(c.id)
        .bind(scope.id())
        .bind(c.project_id)
        .bind(c.provider)
        .bind(&c.external_project_id)
        .bind(&c.external_environment)
        .bind(&c.ciphertext)
        .bind(&c.nonce)
        .bind(c.key_version)
        .bind(&c.credential_prefix)
        .bind(&c.metadata)
        .bind(now)
        .bind(created_by)
        .execute(&mut *tx)
        .await?;
    }
    // The project's own settings carry the provider ids the rollout path reads.
    if let (Some(p), "flagsmith") = (c.project_id, c.provider) {
        crate::q(
            "UPDATE projects SET settings = settings || jsonb_strip_nulls(jsonb_build_object('flagsmith_project_id', $2::bigint, 'flagsmith_environment', $3::text)) WHERE id = $1",
        )
        .bind(p)
        .bind(c.external_project_id.as_deref().and_then(|s| s.parse::<i64>().ok()))
        .bind(&c.external_environment)
        .execute(&mut *tx)
        .await?;
    }
    let corr = Uuid::now_v7();
    write_audit(
        &mut tx,
        scope.id(),
        AuditEntry {
            actor,
            action: if existed { "integration.updated" } else { "integration.connected" },
            subject_type: "integration",
            subject_id: Some(c.id),
            release_id: None,
            before: None,
            // never the credential, not even a hash of it
            after: Some(json!({ "provider": c.provider, "project_id": c.project_id, "external_project_id": c.external_project_id, "external_environment": c.external_environment, "credential_suffix": c.credential_prefix })),
            correlation_id: corr,
        },
    )
    .await?;
    enqueue_outbox(
        &mut tx,
        scope.id(),
        OutboxEvent {
            event_type: "integration.connected",
            aggregate_type: "integration",
            aggregate_id: c.id,
            payload: json!({ "integration_id": c.id, "provider": c.provider }),
            correlation_id: corr,
        },
    )
    .await?;
    let row = crate::q(&format!(
        "SELECT {VIEW_COLS} FROM integrations WHERE id = $1"
    ))
    .bind(c.id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(view(&row))
}

/// The sealed credential for a project's provider connection (service use only).
pub async fn load_credential(
    pool: &PgPool,
    scope: OrganizationScope,
    provider: &str,
    project_id: Uuid,
) -> RepoResult<Option<StoredCredential>> {
    let mut tx = begin(pool, scope).await?;
    let row = crate::q(
        "SELECT id, credential_ciphertext, credential_nonce, credential_key_version, external_project_id, external_environment, metadata FROM integrations \
         WHERE provider = $1 AND project_id = $2 AND deleted_at IS NULL AND status <> 'invalid_credentials' AND credential_ciphertext IS NOT NULL",
    )
    .bind(provider)
    .bind(project_id)
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row.map(|r| StoredCredential {
        id: r.get("id"),
        ciphertext: r.get("credential_ciphertext"),
        nonce: r.get("credential_nonce"),
        key_version: r.get("credential_key_version"),
        external_project_id: r.get("external_project_id"),
        external_environment: r.get("external_environment"),
        metadata: r.get("metadata"),
    }))
}

/// Records the outcome of a live check. `error_class = None` means healthy.
pub async fn mark_checked(
    pool: &PgPool,
    scope: OrganizationScope,
    id: Uuid,
    error_class: Option<&str>,
    now: DateTime<Utc>,
) -> RepoResult<()> {
    let status = match error_class {
        None => "connected",
        Some("invalid_credentials") => "invalid_credentials",
        Some(_) => "unreachable",
    };
    let mut tx = begin(pool, scope).await?;
    crate::q("UPDATE integrations SET status = CASE WHEN status = 'drift' AND $2 = 'connected' THEN 'drift' ELSE $2 END, last_checked_at = $3, last_error_class = $4 WHERE id = $1 AND deleted_at IS NULL")
        .bind(id)
        .bind(status)
        .bind(now)
        .bind(error_class)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

/// Flags drift detected by the reconcile loop; the release then needs attention before it can start.
pub async fn set_drift(
    pool: &PgPool,
    scope: OrganizationScope,
    id: Uuid,
    drift: bool,
) -> RepoResult<()> {
    let mut tx = begin(pool, scope).await?;
    crate::q("UPDATE integrations SET status = CASE WHEN $2 THEN 'drift' ELSE 'connected' END WHERE id = $1 AND deleted_at IS NULL AND status IN ('connected','drift')")
        .bind(id)
        .bind(drift)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

/// Soft-deletes the connection, wipes the credential, and pauses running releases that depended on it.
pub async fn disconnect(
    pool: &PgPool,
    scope: OrganizationScope,
    actor: &Actor,
    id: Uuid,
) -> RepoResult<usize> {
    require(actor, Permission::IntegrationManage)?;
    let mut tx = begin(pool, scope).await?;
    let row = crate::q("SELECT provider, project_id FROM integrations WHERE id = $1 AND deleted_at IS NULL FOR UPDATE").bind(id).fetch_optional(&mut *tx).await?.ok_or(RepoError::NotFound)?;
    let provider: String = row.get("provider");
    let project: Option<Uuid> = row.get("project_id");
    crate::q("UPDATE integrations SET deleted_at = now(), credential_ciphertext = NULL, credential_nonce = NULL, credential_prefix = NULL, status = 'invalid_credentials' WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    let mut paused = 0;
    if let (Some(p), "flagsmith") = (project, provider.as_str()) {
        let sys = Actor::System {
            label: "control-plane",
        };
        let running = crate::q("SELECT id FROM releases WHERE project_id = $1 AND status = 'running' AND deleted_at IS NULL FOR UPDATE").bind(p).fetch_all(&mut *tx).await?;
        for r in running {
            let rid: Uuid = r.get("id");
            apply_command_tx(
                &mut tx,
                scope,
                rid,
                Command::ProviderFailure,
                &sys,
                Some("integration disconnected"),
            )
            .await?;
            paused += 1;
        }
    }
    write_audit(
        &mut tx,
        scope.id(),
        AuditEntry {
            actor,
            action: "integration.disconnected",
            subject_type: "integration",
            subject_id: Some(id),
            release_id: None,
            before: Some(json!({ "provider": provider })),
            after: Some(json!({ "paused_releases": paused })),
            correlation_id: Uuid::now_v7(),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(paused)
}

/// Sets provider ids and the business metric on a project without touching other settings.
pub async fn set_project_mapping(
    pool: &PgPool,
    scope: OrganizationScope,
    actor: &Actor,
    project_id: Uuid,
    flagsmith_project_id: Option<i64>,
    flagsmith_environment: Option<String>,
    business_metric: Option<String>,
) -> RepoResult<Value> {
    require(actor, Permission::ProjectUpdate)?;
    if let Some(m) = &business_metric {
        let ok = (2..=64).contains(&m.len())
            && m.contains('.')
            && m.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'.');
        if !ok {
            return Err(RepoError::Validation(
                "validation.failed: business_metric must look like payment.failed".into(),
            ));
        }
    }
    let mut tx = begin(pool, scope).await?;
    let before: Value =
        crate::q("SELECT settings FROM projects WHERE id = $1 AND deleted_at IS NULL FOR UPDATE")
            .bind(project_id)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(RepoError::NotFound)?
            .get("settings");
    let row = crate::q(
        "UPDATE projects SET settings = settings || jsonb_strip_nulls(jsonb_build_object('flagsmith_project_id', $2::bigint, 'flagsmith_environment', $3::text, 'business_metric', $4::text)) \
         WHERE id = $1 RETURNING settings",
    )
    .bind(project_id)
    .bind(flagsmith_project_id)
    .bind(&flagsmith_environment)
    .bind(&business_metric)
    .fetch_one(&mut *tx)
    .await?;
    let after: Value = row.get("settings");
    write_audit(
        &mut tx,
        scope.id(),
        AuditEntry {
            actor,
            action: "project.updated",
            subject_type: "project",
            subject_id: Some(project_id),
            release_id: None,
            before: Some(before),
            after: Some(after.clone()),
            correlation_id: Uuid::now_v7(),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}

/// Records that the GitHub App covers a project's repository. No credential is stored: the app authenticates
/// with its own key, and installation tokens are short-lived and kept in memory only.
pub struct GithubInstallation<'a> {
    pub account: &'a str,
    pub installation_id: i64,
    pub repository: &'a str,
    pub selection: &'a str,
}
pub async fn record_github_installation(
    pool: &PgPool,
    scope: OrganizationScope,
    actor: &Actor,
    project_id: Uuid,
    inst: GithubInstallation<'_>,
) -> RepoResult<IntegrationView> {
    let GithubInstallation {
        account,
        installation_id,
        repository,
        selection,
    } = inst;
    require(actor, Permission::IntegrationManage)?;
    let created_by = match actor {
        Actor::User { id, .. } => Some(*id),
        Actor::System { .. } => None,
    };
    let meta = json!({ "repository": repository, "repository_selection": selection });
    let mut tx = begin(pool, scope).await?;
    let existing = crate::q("SELECT id FROM integrations WHERE provider = 'github' AND project_id = $1 AND deleted_at IS NULL FOR UPDATE").bind(project_id).fetch_optional(&mut *tx).await?;
    let id: Uuid = match existing {
        Some(r) => {
            let id: Uuid = r.get("id");
            crate::q("UPDATE integrations SET status = 'connected', external_account = $2, external_project_id = $3, metadata = $4, last_checked_at = now(), last_error_class = NULL WHERE id = $1")
                .bind(id)
                .bind(account)
                .bind(installation_id.to_string())
                .bind(&meta)
                .execute(&mut *tx)
                .await?;
            id
        }
        None => {
            let id = Uuid::now_v7();
            crate::q("INSERT INTO integrations (id, organization_id, project_id, provider, status, external_account, external_project_id, metadata, last_checked_at, created_by) VALUES ($1,$2,$3,'github','connected',$4,$5,$6,now(),$7)")
                .bind(id)
                .bind(scope.id())
                .bind(project_id)
                .bind(account)
                .bind(installation_id.to_string())
                .bind(&meta)
                .bind(created_by)
                .execute(&mut *tx)
                .await?;
            write_audit(
                &mut tx,
                scope.id(),
                AuditEntry { actor, action: "integration.connected", subject_type: "integration", subject_id: Some(id), release_id: None, before: None, after: Some(json!({ "provider": "github", "repository": repository, "installation_id": installation_id })), correlation_id: Uuid::now_v7() },
            )
            .await?;
            id
        }
    };
    let row = crate::q(&format!(
        "SELECT {VIEW_COLS} FROM integrations WHERE id = $1"
    ))
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(view(&row))
}
