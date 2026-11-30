//! Integration tests against a real PostgreSQL (docker compose `postgres`). They apply migrations
//! themselves, create unique tenants per test, and never truncate shared data.
use chrono::{Duration, Utc};
use domain::{Command, OrganizationScope, ReleaseStatus, Role};
use persistence::audit::Actor;
use persistence::error::RepoError;
use persistence::releases::{apply_command, create_release, get_release, NewRelease};
use persistence::{approvals, identity, projects, tenant};
use sqlx::{postgres::PgPoolOptions, PgPool, Row};
use uuid::Uuid;

async fn pool() -> PgPool {
    let url = std::env::var("TEST_DATABASE_URL")
        .unwrap_or_else(|_| "postgres://releasemind:releasemind@localhost:5432/releasemind".into());
    let pool = PgPoolOptions::new()
        .max_connections(4)
        .connect(&url)
        .await
        .expect(
        "PostgreSQL unreachable: run `docker compose up -d` (set TEST_DATABASE_URL to override)",
    );
    persistence::MIGRATOR.run(&pool).await.expect("migrations");
    pool
}

fn tag() -> String {
    Uuid::new_v4().simple().to_string()[..12].to_string()
}

struct World {
    pool: PgPool,
    scope: OrganizationScope,
    owner: Actor,
    project_id: Uuid,
}

async fn user(pool: &PgPool, label: &str) -> Uuid {
    identity::upsert_user(
        pool,
        &format!("user_{label}_{}", tag()),
        &format!("{label}@example.test"),
        Some(label),
    )
    .await
    .unwrap()
    .id
}

async fn world() -> World {
    let pool = pool().await;
    let uid = user(&pool, "owner").await;
    let m = identity::create_organization(&pool, uid, "PayFlow", &format!("payflow-{}", tag()))
        .await
        .unwrap();
    let scope = OrganizationScope::new(m.organization_id);
    let owner = Actor::User {
        id: uid,
        role: Role::Owner,
    };
    let p = projects::create_project(
        &pool,
        scope,
        &owner,
        "proj_payflow",
        &format!("proj-{}", tag()),
        None,
    )
    .await
    .unwrap();
    let project_id: Uuid = p["id"].as_str().unwrap().parse().unwrap();
    World {
        pool,
        scope,
        owner,
        project_id,
    }
}

fn new_release(w: &World, name: &str) -> NewRelease {
    let mut n = NewRelease::with_defaults(w.project_id, name, "production");
    n.flags = vec![(
        "release_payment_v2".into(),
        Some("payment_v2_canary".into()),
    )];
    n
}

async fn id_of(v: &serde_json::Value) -> Uuid {
    v["id"].as_str().unwrap().parse().unwrap()
}

async fn running_release(w: &World, name: &str) -> Uuid {
    let rel = create_release(&w.pool, w.scope, &w.owner, new_release(w, name))
        .await
        .unwrap();
    let id = id_of(&rel).await;
    let sys = Actor::System {
        label: "orchestrator",
    };
    apply_command(&w.pool, w.scope, id, Command::Analyze, &w.owner, None)
        .await
        .unwrap();
    apply_command(&w.pool, w.scope, id, Command::AnalysisComplete, &sys, None)
        .await
        .unwrap();
    apply_command(&w.pool, w.scope, id, Command::Start, &w.owner, None)
        .await
        .unwrap();
    id
}

/// Simulates the orchestrator's verified apply of stage 1 (M3 implements the real path).
async fn activate_stage_one_with_pass(w: &World, release_id: Uuid) -> Uuid {
    let st = sqlx::query("SELECT id FROM rollout_stages WHERE release_id = $1 AND position = 1")
        .bind(release_id)
        .fetch_one(&w.pool)
        .await
        .unwrap();
    let stage_id: Uuid = st.get("id");
    sqlx::query(
        "UPDATE rollout_stages SET status='active', activated_at=now(), window_started_at=now() - interval '10 minutes', \
         window_closes_at=now() - interval '5 minutes' WHERE id=$1",
    )
    .bind(stage_id)
    .execute(&w.pool)
    .await
    .unwrap();
    sqlx::query("UPDATE releases SET current_percentage = 1 WHERE id = $1")
        .bind(release_id)
        .execute(&w.pool)
        .await
        .unwrap();
    // Canonical healthy window: 99.2 % success, 0.8 % failure, P95 280 ms, 1 000 samples.
    sqlx::query(
        "INSERT INTO release_decisions (id, organization_id, release_id, stage_id, window_start, window_end, result, checks, \
         sample_count, sufficient, policy_snapshot_hash, telemetry_source, evaluator_version, inputs_hash) \
         VALUES ($1,$2,$3,$4, now() - interval '10 minutes', now() - interval '5 minutes', 'pass', \
         '[{\"name\":\"payment_failure_rate\",\"observed\":0.8,\"threshold\":1.5,\"comparator\":\"<=\",\"passed\":true},\
           {\"name\":\"p95_latency\",\"observed\":280,\"threshold\":500,\"comparator\":\"<=\",\"passed\":true}]'::jsonb, \
         1000, true, 'sha256:test', 'application', 'v1', $5)",
    )
    .bind(Uuid::now_v7())
    .bind(w.scope.id())
    .bind(release_id)
    .bind(stage_id)
    .bind(format!("hash-{}", tag()))
    .execute(&w.pool)
    .await
    .unwrap();
    stage_id
}

async fn count(pool: &PgPool, sql: &str, id: Uuid) -> i64 {
    sqlx::query(sql)
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
        .get("c")
}

#[tokio::test]
async fn lifecycle_writes_audit_and_outbox_per_transition() {
    let w = world().await;
    let sys = Actor::System {
        label: "orchestrator",
    };
    let rel = create_release(
        &w.pool,
        w.scope,
        &w.owner,
        new_release(&w, "Payment Engine V2"),
    )
    .await
    .unwrap();
    let id = id_of(&rel).await;
    assert_eq!(rel["status"], "draft");
    assert_eq!(rel["stages"].as_array().unwrap().len(), 6);

    let steps: [(Command, &Actor, &str, &str); 5] = [
        (Command::Analyze, &w.owner, "T1", "analyzing"),
        (Command::AnalysisDegraded, &sys, "T2", "ready"),
        (Command::Start, &w.owner, "T3", "running"),
        (Command::OperatorPause, &w.owner, "T7", "paused"),
        (Command::Resume, &w.owner, "T8", "running"),
    ];
    for (cmd, actor, tid, to) in steps {
        let a = apply_command(
            &w.pool,
            w.scope,
            id,
            cmd,
            actor,
            Some("planned pause for review"),
        )
        .await
        .unwrap();
        assert_eq!(a.transition_id, tid);
        assert_eq!(a.to.as_str(), to);
    }
    // creation + 5 transitions: each wrote exactly one audit row and one outbox row.
    assert_eq!(
        count(
            &w.pool,
            "SELECT count(*) AS c FROM audit_logs WHERE release_id = $1",
            id
        )
        .await,
        6
    );
    assert_eq!(
        count(&w.pool, "SELECT count(*) AS c FROM outbox_events WHERE aggregate_id = $1 AND aggregate_type='release'", id).await,
        6
    );
    // T3 authorised stage 1 at 0 % until verified.
    let rel = get_release(&w.pool, w.scope, id).await.unwrap();
    assert_eq!(rel["current_percentage"], 0);
    assert_eq!(rel["target_percentage"], 1);
    assert_eq!(rel["stages"][0]["status"], "authorized");
    assert_eq!(rel["version"], 6);
}

#[tokio::test]
async fn rollback_and_cancel_paths() {
    let w = world().await;
    let sys = Actor::System {
        label: "orchestrator",
    };
    let id = running_release(&w, "Rollback Candidate").await;
    let a = apply_command(
        &w.pool,
        w.scope,
        id,
        Command::RollbackAuthorized,
        &w.owner,
        Some("p95 regression in canary"),
    )
    .await
    .unwrap();
    assert_eq!(a.transition_id, "T9");
    assert_eq!(
        apply_command(&w.pool, w.scope, id, Command::RollbackVerified, &sys, None)
            .await
            .unwrap()
            .transition_id,
        "T10"
    );
    let rel = get_release(&w.pool, w.scope, id).await.unwrap();
    assert_eq!(rel["status"], "rolled_back");
    assert!(rel["completed_at"].is_string());
    // rollback while rolled_back/completed is illegal
    assert!(matches!(
        apply_command(
            &w.pool,
            w.scope,
            id,
            Command::RollbackAuthorized,
            &w.owner,
            Some("again please sir")
        )
        .await,
        Err(RepoError::InvalidTransition(_))
    ));
    // T13 cancel from draft
    let d = create_release(&w.pool, w.scope, &w.owner, new_release(&w, "Cancel Me"))
        .await
        .unwrap();
    let did = id_of(&d).await;
    assert_eq!(
        apply_command(&w.pool, w.scope, did, Command::Cancel, &w.owner, None)
            .await
            .unwrap()
            .transition_id,
        "T13"
    );
}

#[tokio::test]
async fn permissions_and_system_only_commands() {
    let w = world().await;
    let id = running_release(&w, "RBAC").await;
    let viewer = Actor::User {
        id: user(&w.pool, "viewer").await,
        role: Role::Viewer,
    };
    let manager = Actor::User {
        id: user(&w.pool, "manager").await,
        role: Role::ReleaseManager,
    };
    // viewer cannot pause
    assert!(matches!(
        apply_command(
            &w.pool,
            w.scope,
            id,
            Command::OperatorPause,
            &viewer,
            Some("viewer trying to pause")
        )
        .await,
        Err(RepoError::Forbidden("release:pause"))
    ));
    // users can never issue system commands (guardrail block is the telemetry engine's)
    assert!(matches!(
        apply_command(
            &w.pool,
            w.scope,
            id,
            Command::GuardrailBlock,
            &manager,
            None
        )
        .await,
        Err(RepoError::Forbidden("system"))
    ));
    // pause needs a reason of at least 10 characters
    assert!(matches!(
        apply_command(
            &w.pool,
            w.scope,
            id,
            Command::OperatorPause,
            &manager,
            Some("short")
        )
        .await,
        Err(RepoError::Validation(_))
    ));
    // failed attempts leave no audit residue beyond creation + analyze + complete + start
    assert_eq!(
        count(
            &w.pool,
            "SELECT count(*) AS c FROM audit_logs WHERE release_id = $1",
            id
        )
        .await,
        4
    );
}

#[tokio::test]
async fn second_start_is_a_noop_and_open_release_is_unique_per_project() {
    let w = world().await;
    let sys = Actor::System {
        label: "orchestrator",
    };
    let id = running_release(&w, "First").await;
    let before = count(
        &w.pool,
        "SELECT count(*) AS c FROM audit_logs WHERE release_id = $1",
        id,
    )
    .await;
    let again = apply_command(&w.pool, w.scope, id, Command::Start, &w.owner, None)
        .await
        .unwrap();
    assert!(again.no_op);
    assert_eq!(
        count(
            &w.pool,
            "SELECT count(*) AS c FROM audit_logs WHERE release_id = $1",
            id
        )
        .await,
        before
    );

    // a second release in the same project cannot start while the first is open
    let second = create_release(&w.pool, w.scope, &w.owner, new_release(&w, "Second"))
        .await
        .unwrap();
    let sid = id_of(&second).await;
    apply_command(&w.pool, w.scope, sid, Command::Analyze, &w.owner, None)
        .await
        .unwrap();
    apply_command(&w.pool, w.scope, sid, Command::AnalysisComplete, &sys, None)
        .await
        .unwrap();
    let err = apply_command(&w.pool, w.scope, sid, Command::Start, &w.owner, None)
        .await
        .unwrap_err();
    assert!(
        matches!(err, RepoError::Conflict("release.project_has_open_release")),
        "{err:?}"
    );
    // the failed start rolled back entirely
    assert_eq!(
        get_release(&w.pool, w.scope, sid).await.unwrap()["status"],
        "ready"
    );
}

#[tokio::test]
async fn start_requires_flag_mapping() {
    let w = world().await;
    let sys = Actor::System {
        label: "orchestrator",
    };
    let mut n = new_release(&w, "No Flags");
    n.flags.clear();
    let id = id_of(&create_release(&w.pool, w.scope, &w.owner, n).await.unwrap()).await;
    apply_command(&w.pool, w.scope, id, Command::Analyze, &w.owner, None)
        .await
        .unwrap();
    apply_command(&w.pool, w.scope, id, Command::AnalysisComplete, &sys, None)
        .await
        .unwrap();
    assert!(matches!(
        apply_command(&w.pool, w.scope, id, Command::Start, &w.owner, None).await,
        Err(RepoError::Precondition("release.feature_required"))
    ));
}

#[tokio::test]
async fn tenant_isolation_matrix_over_twelve_resources() {
    let a = world().await;
    let b = world().await;
    let id = running_release(&a, "Tenant A").await;
    let stage = activate_stage_one_with_pass(&a, id).await;
    let owner_a = match &a.owner {
        Actor::User { id, .. } => *id,
        _ => unreachable!(),
    };
    // seed remaining resource kinds as the table owner (bypasses RLS) for tenant A
    sqlx::query("INSERT INTO integrations (id, organization_id, project_id, provider) VALUES ($1,$2,$3,'flagsmith')")
        .bind(Uuid::now_v7()).bind(a.scope.id()).bind(a.project_id).execute(&a.pool).await.unwrap();
    sqlx::query("INSERT INTO api_keys (id, organization_id, project_id, name, prefix, key_hash) VALUES ($1,$2,$3,'ci','abcd1234',$4)")
        .bind(Uuid::now_v7()).bind(a.scope.id()).bind(a.project_id).bind(tag()).execute(&a.pool).await.unwrap();
    sqlx::query("INSERT INTO incidents (id, organization_id, project_id, release_id, title, severity, trigger) VALUES ($1,$2,$3,$4,'p95 regression','major','guardrail_block')")
        .bind(Uuid::now_v7()).bind(a.scope.id()).bind(a.project_id).bind(id).execute(&a.pool).await.unwrap();
    sqlx::query("INSERT INTO approvals (id, organization_id, release_id, stage_id, kind, requested_by, expires_at) VALUES ($1,$2,$3,$4,'stage_advance',$5, now() + interval '1 day')")
        .bind(Uuid::now_v7()).bind(a.scope.id()).bind(id).bind(stage).bind(owner_a).execute(&a.pool).await.unwrap();

    let tables = [
        "projects",
        "releases",
        "rollout_stages",
        "release_flags",
        "release_decisions",
        "approvals",
        "audit_logs",
        "outbox_events",
        "integrations",
        "api_keys",
        "incidents",
        "memberships",
    ];
    for t in tables {
        let q = format!("SELECT count(*) AS c FROM {t}");
        let mut ta = tenant::begin(&a.pool, a.scope).await.unwrap();
        let seen_a: i64 = sqlx::query(&q).fetch_one(&mut *ta).await.unwrap().get("c");
        let mut tb = tenant::begin(&b.pool, b.scope).await.unwrap();
        let seen_b_of_a: i64 = sqlx::query(&format!(
            "SELECT count(*) AS c FROM {t} WHERE organization_id = $1"
        ))
        .bind(a.scope.id())
        .fetch_one(&mut *tb)
        .await
        .unwrap()
        .get("c");
        assert!(seen_a > 0, "{t}: tenant A should see its own rows");
        assert_eq!(seen_b_of_a, 0, "{t}: tenant B must not see tenant A rows");
        // forged insert for another tenant is rejected by WITH CHECK
    }
    // fail-closed: no tenant bound => nothing visible
    let mut raw = a.pool.begin().await.unwrap();
    sqlx::query("SET LOCAL ROLE releasemind_app")
        .execute(&mut *raw)
        .await
        .unwrap();
    let none: i64 = sqlx::query("SELECT count(*) AS c FROM releases")
        .fetch_one(&mut *raw)
        .await
        .unwrap()
        .get("c");
    assert_eq!(none, 0);
    drop(raw);
    // repository level: foreign release is NotFound (404), not Forbidden
    assert!(matches!(
        get_release(&b.pool, b.scope, id).await,
        Err(RepoError::NotFound)
    ));
    assert!(matches!(
        apply_command(
            &b.pool,
            b.scope,
            id,
            Command::OperatorPause,
            &b.owner,
            Some("cross tenant attempt")
        )
        .await,
        Err(RepoError::NotFound)
    ));
    // forged insert into A's project from B's scope fails
    let forged = create_release(
        &b.pool,
        b.scope,
        &b.owner,
        NewRelease::with_defaults(a.project_id, "Forged", "production"),
    )
    .await;
    assert!(matches!(forged, Err(RepoError::NotFound)));
    let mut tb = tenant::begin(&b.pool, b.scope).await.unwrap();
    let ins = sqlx::query(
        "INSERT INTO projects (id, organization_id, name, slug) VALUES ($1,$2,'xx','xx-yy')",
    )
    .bind(Uuid::now_v7())
    .bind(a.scope.id())
    .execute(&mut *tb)
    .await;
    assert!(ins.is_err(), "WITH CHECK must reject cross-tenant insert");
}

#[tokio::test]
async fn audit_log_is_append_only() {
    let w = world().await;
    let _ = running_release(&w, "Immutable").await;
    let mut tx = tenant::begin(&w.pool, w.scope).await.unwrap();
    let upd = sqlx::query("UPDATE audit_logs SET action = 'tampered'")
        .execute(&mut *tx)
        .await;
    assert!(upd.is_err());
    drop(tx);
    // even the table owner is stopped by the trigger
    let owner = sqlx::query("DELETE FROM audit_logs WHERE organization_id = $1")
        .bind(w.scope.id())
        .execute(&w.pool)
        .await;
    assert!(owner.is_err());
}

#[tokio::test]
async fn approval_flow_ttl_self_approval_and_evidence() {
    let w = world().await;
    let id = running_release(&w, "Approvals").await;
    let now = Utc::now();
    // no pass decision yet => cannot request advance
    assert!(matches!(
        approvals::request_stage_approval(&w.pool, w.scope, id, now).await,
        Err(RepoError::Precondition("decision.pass_required"))
    ));
    activate_stage_one_with_pass(&w, id).await;
    let req = approvals::request_stage_approval(&w.pool, w.scope, id, now)
        .await
        .unwrap();
    let approval_id: Uuid = req["approval_id"].as_str().unwrap().parse().unwrap();
    assert_eq!(req["from_percentage"], 1);
    assert_eq!(req["to_percentage"], 5);
    assert_eq!(
        get_release(&w.pool, w.scope, id).await.unwrap()["status"],
        "awaiting_approval"
    );

    // requester (owner, who created the release) cannot self-approve
    assert!(matches!(
        approvals::decide_approval(&w.pool, w.scope, approval_id, &w.owner, true, None, now).await,
        Err(RepoError::Forbidden("approval.self_approval_forbidden"))
    ));
    // a release manager lacks approval:decide
    let manager = Actor::User {
        id: user(&w.pool, "manager").await,
        role: Role::ReleaseManager,
    };
    assert!(matches!(
        approvals::decide_approval(&w.pool, w.scope, approval_id, &manager, true, None, now).await,
        Err(RepoError::Forbidden("approval:decide"))
    ));
    let approver = Actor::User {
        id: user(&w.pool, "approver").await,
        role: Role::Approver,
    };
    // TTL: 86 400 s. One second past expiry => approval.expired
    let late = now + Duration::seconds(86_401);
    assert!(matches!(
        approvals::decide_approval(&w.pool, w.scope, approval_id, &approver, true, None, late)
            .await,
        Err(RepoError::Conflict("approval.expired"))
    ));
    // evidence older than two windows (2 x 300 s) is stale even if the approval is unexpired
    let stale = now + Duration::seconds(601);
    assert!(matches!(
        approvals::decide_approval(&w.pool, w.scope, approval_id, &approver, true, None, stale)
            .await,
        Err(RepoError::Precondition("approval.evidence_stale"))
    ));
    // valid approval
    approvals::decide_approval(
        &w.pool,
        w.scope,
        approval_id,
        &approver,
        true,
        Some("metrics healthy"),
        now,
    )
    .await
    .unwrap();
    let rel = get_release(&w.pool, w.scope, id).await.unwrap();
    assert_eq!(rel["status"], "running");
    assert_eq!(rel["target_percentage"], 5);
    assert_eq!(rel["stages"][1]["status"], "authorized");
    // deciding twice is a conflict
    assert!(matches!(
        approvals::decide_approval(&w.pool, w.scope, approval_id, &approver, true, None, now).await,
        Err(RepoError::Conflict("approval.not_pending"))
    ));
}

#[tokio::test]
async fn rejection_returns_ladder_to_pending_and_expiry_sweep_resumes_release() {
    let w = world().await;
    let id = running_release(&w, "Reject And Expire").await;
    activate_stage_one_with_pass(&w, id).await;
    let now = Utc::now();
    let approver = Actor::User {
        id: user(&w.pool, "approver").await,
        role: Role::Approver,
    };

    let r1 = approvals::request_stage_approval(&w.pool, w.scope, id, now)
        .await
        .unwrap();
    let a1: Uuid = r1["approval_id"].as_str().unwrap().parse().unwrap();
    approvals::decide_approval(
        &w.pool,
        w.scope,
        a1,
        &approver,
        false,
        Some("not today"),
        now,
    )
    .await
    .unwrap();
    let rel = get_release(&w.pool, w.scope, id).await.unwrap();
    assert_eq!(
        (
            rel["status"].as_str().unwrap(),
            rel["stages"][1]["status"].as_str().unwrap()
        ),
        ("running", "pending")
    );

    // request again, let it lapse, sweep
    let r2 = approvals::request_stage_approval(&w.pool, w.scope, id, now)
        .await
        .unwrap();
    let a2: Uuid = r2["approval_id"].as_str().unwrap().parse().unwrap();
    assert_eq!(
        approvals::expire_due_approvals(&w.pool, w.scope, now + Duration::seconds(86_399))
            .await
            .unwrap(),
        0
    );
    assert_eq!(
        approvals::expire_due_approvals(&w.pool, w.scope, now + Duration::seconds(86_400))
            .await
            .unwrap(),
        1
    );
    let st: String = sqlx::query("SELECT status FROM approvals WHERE id = $1")
        .bind(a2)
        .fetch_one(&w.pool)
        .await
        .unwrap()
        .get("status");
    assert_eq!(st, "expired");
    assert_eq!(
        get_release(&w.pool, w.scope, id).await.unwrap()["status"],
        "running"
    );
    assert_eq!(
        ReleaseStatus::parse("running"),
        Some(ReleaseStatus::Running)
    );
}

#[tokio::test]
async fn backend_has_work_answers_through_the_cross_tenant_functions() {
    let pool = pool().await;
    // Shared database: other tests may leave active releases, so only the call itself is asserted.
    persistence::backend_has_work(&pool)
        .await
        .expect("backend_has_work runs against the migrated schema");
}
