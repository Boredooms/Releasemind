//! Stage application bookkeeping for the orchestrator: every provider write is recorded as a
//! `release_operation`, and a stage only becomes `active` after a verified read-back.
use crate::audit::{enqueue_outbox, write_audit, Actor, AuditEntry, OutboxEvent};
use crate::error::{RepoError, RepoResult};
use crate::releases::apply_command_tx;
use crate::tenant::begin;
use domain::{Command, OrganizationScope};
use serde_json::{json, Value};
use sqlx::{PgPool, Row};
use uuid::Uuid;

const ACTOR: Actor = Actor::System {
    label: "orchestrator",
};

#[derive(Debug, Clone)]
pub struct StageToApply {
    pub release_id: Uuid,
    pub project_id: Uuid,
    pub stage_id: Uuid,
    pub position: i16,
    pub percentage: i16,
    pub is_terminal: bool,
    pub environment: String,
    pub segment_key: Option<String>,
    pub segment_id: Option<i64>,
    pub flagsmith_project_id: Option<i64>,
}

/// The lowest-position stage of the release that is `authorized` and not yet applied.
pub async fn load_authorized_stage(
    pool: &PgPool,
    scope: OrganizationScope,
    release_id: Uuid,
) -> RepoResult<Option<StageToApply>> {
    let mut tx = begin(pool, scope).await?;
    let row = crate::q(
        "SELECT s.id AS stage_id, r.project_id, s.position, s.percentage, r.environment, \
                (SELECT max(position) FROM rollout_stages WHERE release_id = r.id) = s.position AS is_terminal, \
                f.segment_key, f.segment_id, \
                nullif(p.settings->>'flagsmith_project_id','')::bigint AS fs_project \
         FROM rollout_stages s \
         JOIN releases r ON r.id = s.release_id \
         JOIN projects p ON p.id = r.project_id \
         LEFT JOIN LATERAL (SELECT segment_key, segment_id FROM release_flags WHERE release_id = r.id ORDER BY created_at LIMIT 1) f ON true \
         WHERE s.release_id = $1 AND s.status IN ('authorized','applying') AND r.status = 'running' \
         ORDER BY s.position LIMIT 1",
    )
    .bind(release_id)
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row.map(|r| StageToApply {
        release_id,
        project_id: r.get("project_id"),
        stage_id: r.get("stage_id"),
        position: r.get("position"),
        percentage: r.get("percentage"),
        is_terminal: r.get("is_terminal"),
        environment: r.get("environment"),
        segment_key: r.get("segment_key"),
        segment_id: r.get("segment_id"),
        flagsmith_project_id: r.get("fs_project"),
    }))
}

/// Remembers the provider segment id once it has been resolved by name.
pub async fn record_segment_id(
    pool: &PgPool,
    scope: OrganizationScope,
    release_id: Uuid,
    segment_id: i64,
) -> RepoResult<()> {
    let mut tx = begin(pool, scope).await?;
    crate::q(
        "UPDATE release_flags SET segment_id = $2 WHERE release_id = $1 AND segment_id IS NULL",
    )
    .bind(release_id)
    .bind(segment_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Marks the stage `applying` and opens an `in_flight` operation. The operation key makes retries idempotent.
pub async fn begin_apply(
    pool: &PgPool,
    scope: OrganizationScope,
    stage: &StageToApply,
) -> RepoResult<Uuid> {
    let mut tx = begin(pool, scope).await?;
    // A retry supersedes any operation still in flight; the read-first write reconciles its outcome.
    crate::q("UPDATE release_operations SET status = 'orphaned', completed_at = now() WHERE stage_id = $1 AND status = 'in_flight'")
        .bind(stage.stage_id)
        .execute(&mut *tx)
        .await?;
    crate::q(
        "UPDATE rollout_stages SET status = 'applying' WHERE id = $1 AND status IN ('authorized', 'applying')",
    )
    .bind(stage.stage_id)
    .execute(&mut *tx)
    .await?;
    let attempt: i64 = crate::q("SELECT count(*) AS c FROM release_operations WHERE stage_id = $1 AND operation_type = 'apply_percentage'")
        .bind(stage.stage_id)
        .fetch_one(&mut *tx)
        .await?
        .get("c");
    let op_id = Uuid::now_v7();
    crate::q(
        "INSERT INTO release_operations (id, organization_id, release_id, stage_id, operation_type, operation_key, attempt, status, desired_state) \
         VALUES ($1,$2,$3,$4,'apply_percentage',$5,$6,'in_flight',$7)",
    )
    .bind(op_id)
    .bind(scope.id())
    .bind(stage.release_id)
    .bind(stage.stage_id)
    .bind(format!("apply:{}:{}", stage.stage_id, attempt + 1))
    .bind((attempt + 1) as i16)
    .bind(json!({ "percentage": stage.percentage, "segment_id": stage.segment_id, "segment_key": stage.segment_key }))
    .execute(&mut *tx)
    .await?;
    write_audit(
        &mut tx,
        scope.id(),
        AuditEntry {
            actor: &ACTOR,
            action: "stage.applying",
            subject_type: "stage",
            subject_id: Some(stage.stage_id),
            release_id: Some(stage.release_id),
            before: Some(json!({ "status": "authorized" })),
            after: Some(json!({ "status": "applying", "percentage": stage.percentage })),
            correlation_id: Uuid::now_v7(),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(op_id)
}

/// The provider read-back matched. Records the operation as applied+verified, activates the stage,
/// supersedes the previous active stage and moves verified exposure, all in one transaction.
pub async fn complete_apply(
    pool: &PgPool,
    scope: OrganizationScope,
    op_id: Uuid,
    stage: &StageToApply,
    observed: u8,
) -> RepoResult<()> {
    let mut tx = begin(pool, scope).await?;
    crate::q("UPDATE release_operations SET status = 'applied', observed_state = $2, completed_at = now(), verified_at = now() WHERE id = $1")
        .bind(op_id)
        .bind(json!({ "percentage": observed }))
        .execute(&mut *tx)
        .await?;
    crate::q("UPDATE rollout_stages SET status = 'completed', completed_at = now() WHERE release_id = $1 AND status = 'active'")
        .bind(stage.release_id)
        .execute(&mut *tx)
        .await?;
    crate::q(
        "UPDATE rollout_stages SET status = 'active', activated_at = now(), window_started_at = now(), \
         window_closes_at = now() + make_interval(secs => COALESCE(window_seconds, (SELECT window_seconds FROM releases WHERE id = $2))) \
         WHERE id = $1",
    )
    .bind(stage.stage_id)
    .bind(stage.release_id)
    .execute(&mut *tx)
    .await?;
    crate::q("UPDATE releases SET current_stage_id = $2, current_percentage = $3, version = version + 1 WHERE id = $1")
        .bind(stage.release_id)
        .bind(stage.stage_id)
        .bind(observed as i16)
        .execute(&mut *tx)
        .await?;
    let corr = Uuid::now_v7();
    write_audit(
        &mut tx,
        scope.id(),
        AuditEntry {
            actor: &ACTOR,
            action: "flagsmith.state.verified",
            subject_type: "stage",
            subject_id: Some(stage.stage_id),
            release_id: Some(stage.release_id),
            before: Some(json!({ "status": "applying" })),
            after: Some(json!({ "status": "active", "percentage": observed })),
            correlation_id: corr,
        },
    )
    .await?;
    enqueue_outbox(
        &mut tx,
        scope.id(),
        OutboxEvent {
            event_type: "rollout.stage.activated",
            aggregate_type: "stage",
            aggregate_id: stage.stage_id,
            payload: json!({ "release_id": stage.release_id, "stage_id": stage.stage_id, "percentage": observed }),
            correlation_id: corr,
        },
    )
    .await?;
    if stage.is_terminal {
        apply_command_tx(
            &mut tx,
            scope,
            stage.release_id,
            Command::TerminalStageVerified,
            &ACTOR,
            None,
        )
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

/// The write or its verification failed. The stage fails, the release pauses at its previous verified
/// exposure, and an incident is opened (one per release+check).
pub async fn fail_apply(
    pool: &PgPool,
    scope: OrganizationScope,
    op_id: Uuid,
    stage: &StageToApply,
    error_code: &str,
    message: &str,
) -> RepoResult<()> {
    let mut tx = begin(pool, scope).await?;
    crate::q("UPDATE release_operations SET status = 'failed', error_code = $2, error_message = left($3, 500), completed_at = now() WHERE id = $1")
        .bind(op_id)
        .bind(error_code)
        .bind(message)
        .execute(&mut *tx)
        .await?;
    crate::q("UPDATE rollout_stages SET status = 'failed' WHERE id = $1")
        .bind(stage.stage_id)
        .execute(&mut *tx)
        .await?;
    apply_command_tx(
        &mut tx,
        scope,
        stage.release_id,
        Command::ProviderFailure,
        &ACTOR,
        Some(error_code),
    )
    .await?;
    let project: Uuid = crate::q("SELECT project_id FROM releases WHERE id = $1")
        .bind(stage.release_id)
        .fetch_one(&mut *tx)
        .await?
        .get("project_id");
    crate::q(
        "INSERT INTO incidents (id, organization_id, project_id, release_id, title, severity, trigger, trigger_check, summary, exposure_at_trigger) \
         VALUES ($1,$2,$3,$4,$5,'major','verification_failure',$6,$7,(SELECT current_percentage FROM releases WHERE id = $4)) \
         ON CONFLICT DO NOTHING",
    )
    .bind(Uuid::now_v7())
    .bind(scope.id())
    .bind(project)
    .bind(stage.release_id)
    .bind(format!("Provider apply failed for stage {}%", stage.percentage))
    .bind(error_code)
    .bind(format!("{error_code}: {}", message.chars().take(300).collect::<String>()))
    .execute(&mut *tx)
    .await?;
    write_audit(
        &mut tx,
        scope.id(),
        AuditEntry {
            actor: &ACTOR,
            action: "verification.failed",
            subject_type: "stage",
            subject_id: Some(stage.stage_id),
            release_id: Some(stage.release_id),
            before: Some(json!({ "status": "applying" })),
            after: Some(json!({ "status": "failed", "error": error_code })),
            correlation_id: Uuid::now_v7(),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Analysis result (T2). With no linked changes the analysis is degraded and the risk is left unknown
/// rather than guessed.
pub async fn complete_analysis(
    pool: &PgPool,
    scope: OrganizationScope,
    release_id: Uuid,
) -> RepoResult<Value> {
    let mut tx = begin(pool, scope).await?;
    let changes = crate::q("SELECT count(*) AS n, COALESCE(sum(files_changed),0) AS files, COALESCE(sum(additions+deletions),0) AS lines, bool_or(ci_status = 'failure') AS ci_failed FROM release_changes WHERE release_id = $1")
        .bind(release_id)
        .fetch_one(&mut *tx)
        .await?;
    let n: i64 = changes.get("n");
    let (cmd, level, score, signals): (Command, Option<&str>, Option<i16>, Value) = if n == 0 {
        (
            Command::AnalysisDegraded,
            None,
            None,
            json!({ "degraded": true, "reason": "no changes linked", "rules_version": 1 }),
        )
    } else {
        let files: i64 = changes.get("files");
        let lines: i64 = changes.get("lines");
        let ci_failed: Option<bool> = changes.get("ci_failed");
        // rules_version 1: size and CI health only, deterministic and explainable.
        let mut score = (files.min(50) + lines.min(2000) / 40) as i16;
        if ci_failed == Some(true) {
            score += 30;
        }
        let score = score.clamp(0, 100);
        let level = match score {
            0..=24 => "low",
            25..=49 => "medium",
            50..=74 => "high",
            _ => "critical",
        };
        (
            Command::AnalysisComplete,
            Some(level),
            Some(score),
            json!({ "changes": n, "files": files, "lines": lines, "ci_failed": ci_failed, "rules_version": 1 }),
        )
    };
    apply_command_tx(&mut tx, scope, release_id, cmd, &ACTOR, None)
        .await
        .map_err(|e| match e {
            RepoError::InvalidTransition(_) => RepoError::Conflict("release.invalid_transition"),
            other => other,
        })?;
    crate::q("UPDATE releases SET risk_level = $2, risk_score = $3, risk_signals = $4, risk_rules_version = 1 WHERE id = $1")
        .bind(release_id)
        .bind(level)
        .bind(score)
        .bind(&signals)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(signals)
}

/// What a rollback must write: the previously verified stage's percentage. At stage 1 there is no
/// previous verified stage, so the split goes to 0 % (ADR-026) and the substitution is recorded.
#[derive(Debug, Clone)]
pub struct RollbackTarget {
    pub release_id: Uuid,
    pub project_id: Uuid,
    pub from_stage_id: Option<Uuid>,
    pub from_percentage: Option<i16>,
    pub target_stage_id: Option<Uuid>,
    pub target_percentage: i16,
    pub substituted: bool,
    pub segment_key: Option<String>,
    pub segment_id: Option<i64>,
    pub flagsmith_project_id: Option<i64>,
}

pub async fn load_rollback(
    pool: &PgPool,
    scope: OrganizationScope,
    release_id: Uuid,
) -> RepoResult<Option<RollbackTarget>> {
    let mut tx = begin(pool, scope).await?;
    let row = crate::q(
        "SELECT r.project_id, r.current_stage_id, cs.position AS cur_pos, cs.percentage AS cur_pct, \
                f.segment_key, f.segment_id, nullif(p.settings->>'flagsmith_project_id','')::bigint AS fs_project, \
                prev.id AS prev_id, prev.percentage AS prev_pct \
         FROM releases r JOIN projects p ON p.id = r.project_id \
         LEFT JOIN rollout_stages cs ON cs.id = r.current_stage_id \
         LEFT JOIN LATERAL (SELECT segment_key, segment_id FROM release_flags WHERE release_id = r.id ORDER BY created_at LIMIT 1) f ON true \
         LEFT JOIN LATERAL (SELECT id, percentage FROM rollout_stages WHERE release_id = r.id AND status = 'completed' AND position < COALESCE(cs.position, 0) ORDER BY position DESC LIMIT 1) prev ON true \
         WHERE r.id = $1 AND r.status = 'rolling_back' AND r.deleted_at IS NULL",
    )
    .bind(release_id)
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row.map(|r| {
        let prev_pct: Option<i16> = r.get("prev_pct");
        RollbackTarget {
            release_id,
            project_id: r.get("project_id"),
            from_stage_id: r.get("current_stage_id"),
            from_percentage: r.get("cur_pct"),
            target_stage_id: r.get("prev_id"),
            target_percentage: prev_pct.unwrap_or(0),
            substituted: prev_pct.is_none(),
            segment_key: r.get("segment_key"),
            segment_id: r.get("segment_id"),
            flagsmith_project_id: r.get("fs_project"),
        }
    }))
}

/// The rollback write was read back equal (T10): operation recorded, current stage rolled back, verified
/// exposure moved to what the provider reported, release `rolled_back`, linked incidents mitigated.
pub async fn complete_rollback(
    pool: &PgPool,
    scope: OrganizationScope,
    t: &RollbackTarget,
    observed: u8,
) -> RepoResult<()> {
    let mut tx = begin(pool, scope).await?;
    crate::q(
        "INSERT INTO release_operations (id, organization_id, release_id, stage_id, operation_type, operation_key, attempt, status, desired_state, observed_state, completed_at, verified_at) \
         VALUES ($1,$2,$3,$4,'rollback',$5,1,'applied',$6,$7,now(),now()) ON CONFLICT DO NOTHING",
    )
    .bind(Uuid::now_v7())
    .bind(scope.id())
    .bind(t.release_id)
    .bind(t.from_stage_id)
    .bind(format!("rollback:{}", t.release_id))
    .bind(json!({ "percentage": t.target_percentage, "substituted_for_disable_feature": t.substituted }))
    .bind(json!({ "percentage": observed }))
    .execute(&mut *tx)
    .await?;
    if let Some(sid) = t.from_stage_id {
        crate::q(
            "UPDATE rollout_stages SET status = 'rolled_back', completed_at = now() WHERE id = $1",
        )
        .bind(sid)
        .execute(&mut *tx)
        .await?;
    }
    crate::q("UPDATE releases SET current_percentage = $2, version = version + 1 WHERE id = $1")
        .bind(t.release_id)
        .bind(observed as i16)
        .execute(&mut *tx)
        .await?;
    apply_command_tx(
        &mut tx,
        scope,
        t.release_id,
        Command::RollbackVerified,
        &ACTOR,
        None,
    )
    .await?;
    crate::q("UPDATE incidents SET status = 'mitigated' WHERE release_id = $1 AND status IN ('open','investigating')")
        .bind(t.release_id)
        .execute(&mut *tx)
        .await?;
    write_audit(
        &mut tx,
        scope.id(),
        AuditEntry {
            actor: &ACTOR,
            action: "flagsmith.state.verified",
            subject_type: "release",
            subject_id: Some(t.release_id),
            release_id: Some(t.release_id),
            before: Some(json!({ "percentage": t.from_percentage })),
            after: Some(json!({ "percentage": observed, "rollback": true, "substituted_for_disable_feature": t.substituted })),
            correlation_id: Uuid::now_v7(),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

/// The rollback write or its verification failed (T11): release `failed`, incident opened, nothing guessed.
pub async fn fail_rollback(
    pool: &PgPool,
    scope: OrganizationScope,
    t: &RollbackTarget,
    error_code: &str,
    message: &str,
) -> RepoResult<()> {
    let mut tx = begin(pool, scope).await?;
    crate::q(
        "INSERT INTO release_operations (id, organization_id, release_id, stage_id, operation_type, operation_key, attempt, status, desired_state, error_code, error_message, completed_at) \
         VALUES ($1,$2,$3,$4,'rollback',$5,1,'failed',$6,$7,left($8,500),now()) ON CONFLICT DO NOTHING",
    )
    .bind(Uuid::now_v7())
    .bind(scope.id())
    .bind(t.release_id)
    .bind(t.from_stage_id)
    .bind(format!("rollback:{}", t.release_id))
    .bind(json!({ "percentage": t.target_percentage }))
    .bind(error_code)
    .bind(message)
    .execute(&mut *tx)
    .await?;
    apply_command_tx(
        &mut tx,
        scope,
        t.release_id,
        Command::RollbackFailed,
        &ACTOR,
        Some(error_code),
    )
    .await?;
    crate::q(
        "INSERT INTO incidents (id, organization_id, project_id, release_id, title, severity, trigger, trigger_check, summary, exposure_at_trigger) \
         VALUES ($1,$2,$3,$4,'Rollback failed: provider state unverified','critical','verification_failure','rollback',$5,(SELECT current_percentage FROM releases WHERE id = $4)) \
         ON CONFLICT DO NOTHING",
    )
    .bind(Uuid::now_v7())
    .bind(scope.id())
    .bind(t.project_id)
    .bind(t.release_id)
    .bind(format!("{error_code}: {}", message.chars().take(300).collect::<String>()))
    .execute(&mut *tx)
    .await?;
    write_audit(
        &mut tx,
        scope.id(),
        AuditEntry {
            actor: &ACTOR,
            action: "verification.failed",
            subject_type: "release",
            subject_id: Some(t.release_id),
            release_id: Some(t.release_id),
            before: Some(json!({ "status": "rolling_back" })),
            after: Some(json!({ "status": "failed", "error": error_code })),
            correlation_id: Uuid::now_v7(),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
