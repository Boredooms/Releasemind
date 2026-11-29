//! Release aggregate: creation and the transactional state machine driver.
use crate::audit::{enqueue_outbox, write_audit, Actor, AuditEntry, OutboxEvent};
use crate::error::{RepoError, RepoResult};
use crate::tenant::{begin, Tx};
use domain::policy::{validate_stages, PolicySnapshot, DEFAULT_LADDER};
use domain::{
    transition, Command, OrganizationScope, Permission, Permission as P, ReleaseStatus, Required,
    Role,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Row};
use uuid::Uuid;

pub struct NewRelease {
    pub project_id: Uuid,
    pub name: String,
    pub environment: String,
    pub window_seconds: i32,
    pub policy: PolicySnapshot,
    pub ladder: Vec<u8>,
    /// (feature_key, segment_key)
    pub flags: Vec<(String, Option<String>)>,
}

impl NewRelease {
    pub fn with_defaults(project_id: Uuid, name: &str, environment: &str) -> Self {
        Self {
            project_id,
            name: name.into(),
            environment: environment.into(),
            window_seconds: 300,
            policy: PolicySnapshot::default(),
            ladder: DEFAULT_LADDER.to_vec(),
            flags: vec![],
        }
    }
}

pub fn authorize(actor: &Actor, required: Required) -> RepoResult<()> {
    match (actor, required) {
        (Actor::System { .. }, _) => Ok(()),
        (Actor::User { .. }, Required::System) => Err(RepoError::Forbidden("system")),
        (Actor::User { role, .. }, Required::Permission(p)) if role.can(p) => Ok(()),
        (Actor::User { .. }, Required::Permission(p)) => Err(RepoError::Forbidden(p.name())),
    }
}

pub fn policy_hash(policy: &Value) -> String {
    let mut h = Sha256::new();
    h.update(policy.to_string().as_bytes());
    format!("sha256:{:x}", h.finalize())
}

pub async fn create_release(
    pool: &PgPool,
    scope: OrganizationScope,
    actor: &Actor,
    new: NewRelease,
) -> RepoResult<Value> {
    authorize(actor, Required::Permission(Permission::ReleaseCreate))?;
    validate_stages(&new.ladder)
        .map_err(|m| RepoError::Validation(format!("release.invalid_stages: {m}")))?;
    let violations = new.policy.validate();
    if let Some(v) = violations.first() {
        return Err(RepoError::Validation(format!(
            "policy.invalid_threshold: {} {}",
            v.field, v.issue
        )));
    }
    let created_by = match actor {
        Actor::User { id, .. } => Some(*id),
        Actor::System { .. } => None,
    };
    let snapshot =
        serde_json::to_value(&new.policy).map_err(|e| RepoError::Validation(e.to_string()))?;
    let hash = policy_hash(&snapshot);
    let release_id = Uuid::now_v7();
    let mut tx = begin(pool, scope).await?;

    let exists = sqlx::query("SELECT 1 FROM projects WHERE id = $1 AND deleted_at IS NULL")
        .bind(new.project_id)
        .fetch_optional(&mut *tx)
        .await?;
    if exists.is_none() {
        return Err(RepoError::NotFound);
    }
    sqlx::query(
        "INSERT INTO releases (id, organization_id, project_id, name, environment, policy_snapshot, \
         policy_snapshot_hash, window_seconds, created_by) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)",
    )
    .bind(release_id)
    .bind(scope.id())
    .bind(new.project_id)
    .bind(&new.name)
    .bind(&new.environment)
    .bind(&snapshot)
    .bind(&hash)
    .bind(new.window_seconds)
    .bind(created_by)
    .execute(&mut *tx)
    .await
    .map_err(|e| match RepoError::from(e) {
        RepoError::Db(sqlx::Error::Database(d)) if d.code().as_deref() == Some("23514") => {
            RepoError::Validation("release name, environment or window violates constraints".into())
        }
        other => other,
    })?;
    for (i, pct) in new.ladder.iter().enumerate() {
        sqlx::query(
            "INSERT INTO rollout_stages (id, organization_id, release_id, position, percentage, requires_approval) \
             VALUES ($1,$2,$3,$4,$5,$6)",
        )
        .bind(Uuid::now_v7())
        .bind(scope.id())
        .bind(release_id)
        .bind((i + 1) as i16)
        .bind(*pct as i16)
        .bind(new.policy.approval_required_for_every_stage)
        .execute(&mut *tx)
        .await?;
    }
    for (feature, segment) in &new.flags {
        sqlx::query(
            "INSERT INTO release_flags (id, organization_id, release_id, feature_key, segment_key, environment) \
             VALUES ($1,$2,$3,$4,$5,$6)",
        )
        .bind(Uuid::now_v7())
        .bind(scope.id())
        .bind(release_id)
        .bind(feature)
        .bind(segment)
        .bind(&new.environment)
        .execute(&mut *tx)
        .await?;
    }
    let corr = Uuid::now_v7();
    write_audit(
        &mut tx,
        scope.id(),
        AuditEntry {
            actor,
            action: "release.created",
            subject_type: "release",
            subject_id: Some(release_id),
            release_id: Some(release_id),
            before: None,
            after: Some(json!({ "name": new.name, "environment": new.environment, "status": "draft", "policy_snapshot_hash": hash })),
            correlation_id: corr,
        },
    )
    .await?;
    enqueue_outbox(
        &mut tx,
        scope.id(),
        OutboxEvent {
            event_type: "release.created",
            aggregate_type: "release",
            aggregate_id: release_id,
            payload: json!({ "release_id": release_id, "project_id": new.project_id }),
            correlation_id: corr,
        },
    )
    .await?;
    let out = fetch_release(&mut tx, release_id)
        .await?
        .ok_or(RepoError::NotFound)?;
    tx.commit().await?;
    Ok(out)
}

async fn fetch_release(tx: &mut Tx, id: Uuid) -> RepoResult<Option<Value>> {
    let row = sqlx::query(
        "SELECT to_jsonb(r) || jsonb_build_object(\
           'stages', COALESCE((SELECT jsonb_agg(to_jsonb(s) - 'threshold_overrides' ORDER BY s.position) \
                               FROM rollout_stages s WHERE s.release_id = r.id), '[]'::jsonb), \
           'flags', COALESCE((SELECT jsonb_agg(jsonb_build_object('feature_key', f.feature_key, 'segment_key', f.segment_key, \
                              'environment', f.environment)) FROM release_flags f WHERE f.release_id = r.id), '[]'::jsonb)) AS j \
         FROM releases r WHERE r.id = $1 AND r.deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(row.map(|r| r.get("j")))
}

pub async fn get_release(pool: &PgPool, scope: OrganizationScope, id: Uuid) -> RepoResult<Value> {
    let mut tx = begin(pool, scope).await?;
    let out = fetch_release(&mut tx, id)
        .await?
        .ok_or(RepoError::NotFound)?;
    tx.commit().await?;
    Ok(out)
}

pub async fn list_releases(pool: &PgPool, scope: OrganizationScope) -> RepoResult<Vec<Value>> {
    let mut tx = begin(pool, scope).await?;
    let rows = sqlx::query(
        "SELECT to_jsonb(x) AS j FROM (SELECT id, organization_id, project_id, name, environment, status, risk_level, \
         current_percentage, target_percentage, version, created_at, started_at, completed_at \
         FROM releases WHERE deleted_at IS NULL ORDER BY created_at DESC LIMIT 200) x",
    )
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(rows.into_iter().map(|r| r.get("j")).collect())
}

pub async fn release_timeline(
    pool: &PgPool,
    scope: OrganizationScope,
    release_id: Uuid,
) -> RepoResult<Vec<Value>> {
    let mut tx = begin(pool, scope).await?;
    let exists = sqlx::query("SELECT 1 FROM releases WHERE id = $1")
        .bind(release_id)
        .fetch_optional(&mut *tx)
        .await?;
    if exists.is_none() {
        return Err(RepoError::NotFound);
    }
    let rows = sqlx::query(
        "SELECT to_jsonb(a) AS j FROM (SELECT id, occurred_at, actor_type, actor_id, actor_label, action, subject_type, \
         subject_id, result, before, after FROM audit_logs WHERE release_id = $1 ORDER BY occurred_at, id LIMIT 500) a",
    )
    .bind(release_id)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(rows.into_iter().map(|r| r.get("j")).collect())
}

#[derive(Debug, Clone)]
pub struct Applied {
    pub transition_id: &'static str,
    pub from: ReleaseStatus,
    pub to: ReleaseStatus,
    pub no_op: bool,
}

/// Applies one state-machine command. Status, stage side effects, audit row and outbox event are
/// written in a single tenant-scoped transaction.
pub async fn apply_command(
    pool: &PgPool,
    scope: OrganizationScope,
    release_id: Uuid,
    cmd: Command,
    actor: &Actor,
    reason: Option<&str>,
) -> RepoResult<Applied> {
    let mut tx = begin(pool, scope).await?;
    let applied = apply_command_tx(&mut tx, scope, release_id, cmd, actor, reason).await?;
    tx.commit().await?;
    Ok(applied)
}

pub async fn apply_command_tx(
    tx: &mut Tx,
    scope: OrganizationScope,
    release_id: Uuid,
    cmd: Command,
    actor: &Actor,
    reason: Option<&str>,
) -> RepoResult<Applied> {
    let row = sqlx::query(
        "SELECT status, project_id, created_by, current_stage_id, window_seconds FROM releases \
         WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(release_id)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(RepoError::NotFound)?;
    let status_s: String = row.get("status");
    let from =
        ReleaseStatus::parse(&status_s).ok_or(RepoError::Precondition("release.unknown_status"))?;
    let project_id: Uuid = row.get("project_id");
    let created_by: Option<Uuid> = row.get("created_by");
    let current_stage_id: Option<Uuid> = row.get("current_stage_id");
    let window_seconds: i32 = row.get("window_seconds");

    let outcome = transition(from, cmd)?;
    authorize(actor, outcome.required)?;
    if outcome.no_op {
        return Ok(Applied {
            transition_id: outcome.id,
            from,
            to: outcome.to,
            no_op: true,
        });
    }
    if outcome.id == "T13" {
        if let Actor::User { id, role } = actor {
            if !matches!(role, Role::Owner | Role::Admin) && created_by != Some(*id) {
                return Err(RepoError::Forbidden("release:create (creator or admin)"));
            }
        }
    }
    if matches!(cmd, Command::OperatorPause | Command::RollbackAuthorized)
        && reason.map(|r| r.trim().len()).unwrap_or(0) < 10
    {
        return Err(RepoError::Validation(
            "validation.failed: reason must be at least 10 characters".into(),
        ));
    }

    let mut current_pct: Option<i16> = None;
    let mut target_pct: Option<i16> = None;
    let mut new_stage: Option<Uuid> = None;
    match outcome.id {
        "T3" => {
            let flags: i64 =
                sqlx::query("SELECT count(*) AS c FROM release_flags WHERE release_id = $1")
                    .bind(release_id)
                    .fetch_one(&mut **tx)
                    .await?
                    .get("c");
            if flags == 0 {
                return Err(RepoError::Precondition("release.feature_required"));
            }
            let drift: i64 = sqlx::query("SELECT count(*) AS c FROM integration_drift WHERE project_id = $1 AND resolved_at IS NULL")
                .bind(project_id)
                .fetch_one(&mut **tx)
                .await?
                .get("c");
            if drift > 0 {
                return Err(RepoError::Conflict("integration.drift_detected"));
            }
            let st = sqlx::query("SELECT id, percentage FROM rollout_stages WHERE release_id = $1 ORDER BY position LIMIT 1")
                .bind(release_id)
                .fetch_optional(&mut **tx)
                .await?
                .ok_or(RepoError::Precondition("release.invalid_stages"))?;
            let sid: Uuid = st.get("id");
            sqlx::query("UPDATE rollout_stages SET status = 'authorized' WHERE id = $1")
                .bind(sid)
                .execute(&mut **tx)
                .await?;
            new_stage = Some(sid);
            current_pct = Some(0);
            target_pct = Some(st.get("percentage"));
        }
        "T7" => {
            if let Some(sid) = current_stage_id {
                sqlx::query("UPDATE rollout_stages SET status = 'paused' WHERE id = $1 AND status = 'active'")
                    .bind(sid)
                    .execute(&mut **tx)
                    .await?;
            }
        }
        "T8" => {
            if let Some(sid) = current_stage_id {
                sqlx::query(
                    "UPDATE rollout_stages SET status = 'active', window_started_at = now(), \
                     window_closes_at = now() + make_interval(secs => COALESCE(window_seconds, $2)) \
                     WHERE id = $1 AND status = 'paused'",
                )
                .bind(sid)
                .bind(window_seconds)
                .execute(&mut **tx)
                .await?;
            }
        }
        "T10" => {
            if let Some(sid) = current_stage_id {
                sqlx::query("UPDATE rollout_stages SET status = 'rolled_back', completed_at = now() WHERE id = $1")
                    .bind(sid)
                    .execute(&mut **tx)
                    .await?;
            }
        }
        _ => {}
    }

    let terminal = outcome.to.is_terminal();
    sqlx::query(
        "UPDATE releases SET status = $2, version = version + 1, \
           started_at = CASE WHEN $3 THEN now() ELSE started_at END, \
           completed_at = CASE WHEN $4 THEN now() ELSE completed_at END, \
           current_stage_id = COALESCE($5, current_stage_id), \
           current_percentage = COALESCE($6, current_percentage), \
           target_percentage = COALESCE($7, target_percentage) \
         WHERE id = $1",
    )
    .bind(release_id)
    .bind(outcome.to.as_str())
    .bind(outcome.id == "T3")
    .bind(terminal)
    .bind(new_stage)
    .bind(current_pct)
    .bind(target_pct)
    .execute(&mut **tx)
    .await?;

    let corr = Uuid::now_v7();
    write_audit(
        tx,
        scope.id(),
        AuditEntry {
            actor,
            action: outcome.audit_action,
            subject_type: "release",
            subject_id: Some(release_id),
            release_id: Some(release_id),
            before: Some(json!({ "status": from.as_str() })),
            after: Some(json!({ "status": outcome.to.as_str(), "transition": outcome.id, "reason": reason })),
            correlation_id: corr,
        },
    )
    .await?;
    enqueue_outbox(
        tx,
        scope.id(),
        OutboxEvent {
            event_type: outcome.outbox_event,
            aggregate_type: "release",
            aggregate_id: release_id,
            payload: json!({ "release_id": release_id, "from": from.as_str(), "to": outcome.to.as_str(), "transition": outcome.id }),
            correlation_id: corr,
        },
    )
    .await?;
    let _ = P::ReleaseRead; // keep permission import grouped with the machine
    Ok(Applied {
        transition_id: outcome.id,
        from,
        to: outcome.to,
        no_op: false,
    })
}
