//! Stage-advance approvals (T4/T5/T6) with TTL, self-approval and evidence-freshness rules.
use crate::audit::{enqueue_outbox, write_audit, Actor, AuditEntry, OutboxEvent};
use crate::error::{RepoError, RepoResult};
use crate::releases::{apply_command_tx, authorize};
use crate::tenant::begin;
use chrono::{DateTime, Duration, Utc};
use domain::{Command, OrganizationScope, Permission, Required};
use serde_json::{json, Value};
use sqlx::{PgPool, Row};
use uuid::Uuid;

/// T4: the current stage has a fresh `pass` decision and the next stage needs approval.
pub async fn request_stage_approval(
    pool: &PgPool,
    scope: OrganizationScope,
    release_id: Uuid,
    now: DateTime<Utc>,
) -> RepoResult<Value> {
    let mut tx = begin(pool, scope).await?;
    let out = request_stage_approval_tx(&mut tx, scope, release_id, now).await?;
    tx.commit().await?;
    Ok(out)
}

/// Same as [`request_stage_approval`] inside the caller's transaction (used by the window closer so the
/// decision and the approval request commit together).
pub async fn request_stage_approval_tx(
    tx: &mut crate::tenant::Tx,
    scope: OrganizationScope,
    release_id: Uuid,
    now: DateTime<Utc>,
) -> RepoResult<Value> {
    let actor = Actor::System {
        label: "orchestrator",
    };
    let rel = crate::q(
        "SELECT created_by, current_stage_id, current_percentage, policy_snapshot FROM releases \
         WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(release_id)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(RepoError::NotFound)?;
    let current_stage: Uuid = rel
        .get::<Option<Uuid>, _>("current_stage_id")
        .ok_or(RepoError::Precondition("release.no_active_stage"))?;
    let requester: Uuid = rel
        .get::<Option<Uuid>, _>("created_by")
        .ok_or(RepoError::Precondition("release.no_owner"))?;
    let from_pct: i16 = rel.get::<Option<i16>, _>("current_percentage").unwrap_or(0);
    let policy: Value = rel.get("policy_snapshot");
    let ttl = policy
        .get("approval_ttl_seconds")
        .and_then(Value::as_i64)
        .unwrap_or(86_400);

    // No stage advance without a fresh `pass` decision.
    let decision = crate::q(
        "SELECT id, result FROM release_decisions WHERE release_id = $1 AND stage_id = $2 \
         ORDER BY evaluated_at DESC LIMIT 1",
    )
    .bind(release_id)
    .bind(current_stage)
    .fetch_optional(&mut **tx)
    .await?;
    let decision = match decision {
        Some(d) if d.get::<String, _>("result") == "pass" => d,
        _ => return Err(RepoError::Precondition("decision.pass_required")),
    };
    let decision_id: Uuid = decision.get("id");

    let next = crate::q(
        "SELECT id, percentage FROM rollout_stages WHERE release_id = $1 AND status = 'pending' ORDER BY position LIMIT 1",
    )
    .bind(release_id)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(RepoError::Precondition("release.no_next_stage"))?;
    let next_id: Uuid = next.get("id");
    let to_pct: i16 = next.get("percentage");

    apply_command_tx(
        tx,
        scope,
        release_id,
        Command::StageEligibleApprovalRequired,
        &actor,
        None,
    )
    .await?;
    crate::q("UPDATE rollout_stages SET status = 'awaiting_approval' WHERE id = $1")
        .bind(next_id)
        .execute(&mut **tx)
        .await?;

    let approval_id = Uuid::now_v7();
    crate::q(
        "INSERT INTO approvals (id, organization_id, release_id, stage_id, kind, from_percentage, to_percentage, \
         requested_by, requested_at, expires_at, decision_id) \
         VALUES ($1,$2,$3,$4,'stage_advance',$5,$6,$7,$8,$9,$10)",
    )
    .bind(approval_id)
    .bind(scope.id())
    .bind(release_id)
    .bind(next_id)
    .bind(from_pct)
    .bind(to_pct)
    .bind(requester)
    .bind(now)
    .bind(now + Duration::seconds(ttl))
    .bind(decision_id)
    .execute(&mut **tx)
    .await?;
    let corr = Uuid::now_v7();
    enqueue_outbox(
        tx,
        scope.id(),
        OutboxEvent {
            event_type: "approval.requested",
            aggregate_type: "approval",
            aggregate_id: approval_id,
            payload: json!({ "approval_id": approval_id, "release_id": release_id, "from": from_pct, "to": to_pct }),
            correlation_id: corr,
        },
    )
    .await?;
    Ok(
        json!({ "approval_id": approval_id, "release_id": release_id, "from_percentage": from_pct, "to_percentage": to_pct }),
    )
}

/// T5 (approve) / T6 (reject).
pub async fn decide_approval(
    pool: &PgPool,
    scope: OrganizationScope,
    approval_id: Uuid,
    actor: &Actor,
    approve: bool,
    reason: Option<&str>,
    now: DateTime<Utc>,
) -> RepoResult<Value> {
    authorize(actor, Required::Permission(Permission::ApprovalDecide))?;
    let decider = match actor {
        Actor::User { id, .. } => *id,
        Actor::System { .. } => return Err(RepoError::Forbidden("approval:decide (user)")),
    };
    let mut tx = begin(pool, scope).await?;
    let ap = crate::q(
        "SELECT release_id, stage_id, status, requested_by, expires_at, to_percentage, decision_id \
         FROM approvals WHERE id = $1 FOR UPDATE",
    )
    .bind(approval_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(RepoError::NotFound)?;
    let release_id: Uuid = ap.get("release_id");
    let stage_id: Option<Uuid> = ap.get("stage_id");
    let status: String = ap.get("status");
    let requested_by: Uuid = ap.get("requested_by");
    let expires_at: DateTime<Utc> = ap.get("expires_at");
    let to_pct: Option<i16> = ap.get("to_percentage");
    if status != "pending" {
        return Err(RepoError::Conflict("approval.not_pending"));
    }
    if expires_at <= now {
        return Err(RepoError::Conflict("approval.expired"));
    }
    let allow_self: bool = crate::q("SELECT COALESCE((settings->>'allow_self_approval')::boolean, false) AS a FROM organizations WHERE id = $1")
        .bind(scope.id())
        .fetch_one(&mut *tx)
        .await?
        .get("a");
    if approve && requested_by == decider && !allow_self {
        return Err(RepoError::Forbidden("approval.self_approval_forbidden"));
    }
    if approve {
        // Evidence must still be valid: latest decision is `pass` and younger than two windows.
        let ev = crate::q(
            "SELECT d.result, d.evaluated_at, r.window_seconds FROM release_decisions d \
             JOIN releases r ON r.id = d.release_id \
             WHERE d.release_id = $1 AND d.stage_id = (SELECT current_stage_id FROM releases WHERE id = $1) \
             ORDER BY d.evaluated_at DESC LIMIT 1",
        )
        .bind(release_id)
        .fetch_optional(&mut *tx)
        .await?;
        let fresh = match ev {
            Some(e) => {
                let evaluated: DateTime<Utc> = e.get("evaluated_at");
                let window: i32 = e.get("window_seconds");
                e.get::<String, _>("result") == "pass"
                    && now - evaluated <= Duration::seconds(2 * window as i64)
            }
            None => false,
        };
        if !fresh {
            return Err(RepoError::Precondition("approval.evidence_stale"));
        }
    }
    let cmd = if approve {
        Command::ApprovalGranted
    } else {
        Command::ApprovalRejected
    };
    apply_command_tx(&mut tx, scope, release_id, cmd, actor, reason).await?;
    crate::q("UPDATE approvals SET status = $2, decided_by = $3, decided_at = $4, reason = $5 WHERE id = $1")
        .bind(approval_id)
        .bind(if approve { "approved" } else { "rejected" })
        .bind(decider)
        .bind(now)
        .bind(reason)
        .execute(&mut *tx)
        .await?;
    if let Some(sid) = stage_id {
        let stage_status = if approve { "authorized" } else { "pending" };
        crate::q("UPDATE rollout_stages SET status = $2 WHERE id = $1")
            .bind(sid)
            .bind(stage_status)
            .execute(&mut *tx)
            .await?;
    }
    if approve {
        crate::q("UPDATE releases SET target_percentage = $2 WHERE id = $1")
            .bind(release_id)
            .bind(to_pct)
            .execute(&mut *tx)
            .await?;
    }
    let corr = Uuid::now_v7();
    write_audit(
        &mut tx,
        scope.id(),
        AuditEntry {
            actor,
            action: if approve { "approval.approved" } else { "approval.rejected" },
            subject_type: "approval",
            subject_id: Some(approval_id),
            release_id: Some(release_id),
            before: Some(json!({ "status": "pending" })),
            after: Some(json!({ "status": if approve { "approved" } else { "rejected" }, "reason": reason })),
            correlation_id: corr,
        },
    )
    .await?;
    if approve {
        enqueue_outbox(
            &mut tx,
            scope.id(),
            OutboxEvent {
                event_type: "rollout.stage.authorized",
                aggregate_type: "stage",
                aggregate_id: stage_id.unwrap_or(release_id),
                payload: json!({ "release_id": release_id, "stage_id": stage_id, "to_percentage": to_pct }),
                correlation_id: corr,
            },
        )
        .await?;
    }
    tx.commit().await?;
    Ok(
        json!({ "approval_id": approval_id, "status": if approve { "approved" } else { "rejected" } }),
    )
}

/// Maintenance sweep: expires pending approvals past `expires_at`; the stage returns to `pending`
/// and the release resumes `running` at its current exposure (no provider write).
pub async fn expire_due_approvals(
    pool: &PgPool,
    scope: OrganizationScope,
    now: DateTime<Utc>,
) -> RepoResult<usize> {
    let actor = Actor::System {
        label: "maintenance-worker",
    };
    let mut tx = begin(pool, scope).await?;
    let due = crate::q("SELECT id, release_id, stage_id FROM approvals WHERE status = 'pending' AND expires_at <= $1 FOR UPDATE")
        .bind(now)
        .fetch_all(&mut *tx)
        .await?;
    for d in &due {
        let id: Uuid = d.get("id");
        let release_id: Uuid = d.get("release_id");
        let stage_id: Option<Uuid> = d.get("stage_id");
        crate::q("UPDATE approvals SET status = 'expired' WHERE id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        if let Some(sid) = stage_id {
            crate::q("UPDATE rollout_stages SET status = 'pending' WHERE id = $1 AND status = 'awaiting_approval'")
                .bind(sid)
                .execute(&mut *tx)
                .await?;
        }
        // Rejection path returns the release to `running`; the system actor performs it.
        apply_command_tx(
            &mut tx,
            scope,
            release_id,
            Command::ApprovalRejected,
            &actor,
            Some("approval expired"),
        )
        .await?;
        write_audit(
            &mut tx,
            scope.id(),
            AuditEntry {
                actor: &actor,
                action: "approval.expired",
                subject_type: "approval",
                subject_id: Some(id),
                release_id: Some(release_id),
                before: Some(json!({ "status": "pending" })),
                after: Some(json!({ "status": "expired" })),
                correlation_id: Uuid::now_v7(),
            },
        )
        .await?;
    }
    tx.commit().await?;
    Ok(due.len())
}

/// Cross-tenant: which organisations have approvals past their TTL (SECURITY DEFINER lookup).
pub async fn orgs_with_expired_approvals(
    pool: &PgPool,
    now: DateTime<Utc>,
) -> RepoResult<Vec<Uuid>> {
    let mut tx = crate::tenant::begin_unscoped(pool).await?;
    let rows = crate::q("SELECT organization_id FROM orgs_with_expired_approvals($1)")
        .bind(now)
        .fetch_all(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(rows.into_iter().map(|r| r.get("organization_id")).collect())
}
