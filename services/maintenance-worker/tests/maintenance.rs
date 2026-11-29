//! Maintenance sweeps against real PostgreSQL and Redis.
use application::coordination::Coordination;
use chrono::{Duration, Utc};
use domain::policy::PolicySnapshot;
use domain::{Command, OrganizationScope, Role};
use maintenance_worker::{expire_approvals, tick};
use persistence::audit::Actor;
use persistence::releases::{apply_command, create_release, get_release, NewRelease};
use persistence::{approvals, identity, projects};
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};
use uuid::Uuid;

fn tag() -> String {
    Uuid::new_v4().simple().to_string()[..10].to_string()
}

async fn pool() -> PgPool {
    let url = std::env::var("TEST_DATABASE_URL")
        .unwrap_or_else(|_| "postgres://releasemind:releasemind@localhost:5432/releasemind".into());
    let pool = PgPoolOptions::new()
        .max_connections(4)
        .connect(&url)
        .await
        .expect("run `docker compose up -d`");
    persistence::MIGRATOR.run(&pool).await.unwrap();
    pool
}

/// A release awaiting approval for 1% -> 5%, built through the real code paths.
async fn pending_approval(pool: &PgPool) -> (OrganizationScope, Uuid, Uuid) {
    let uid = identity::upsert_user(pool, &format!("user_{}", tag()), "owner@example.test", None)
        .await
        .unwrap()
        .id;
    let m = identity::create_organization(pool, uid, "PayFlow", &format!("payflow-{}", tag()))
        .await
        .unwrap();
    let scope = OrganizationScope::new(m.organization_id);
    let owner = Actor::User {
        id: uid,
        role: Role::Owner,
    };
    let p = projects::create_project(
        pool,
        scope,
        &owner,
        "proj_payflow",
        &format!("proj-{}", tag()),
        None,
    )
    .await
    .unwrap();
    let project_id: Uuid = p["id"].as_str().unwrap().parse().unwrap();
    let mut n = NewRelease::with_defaults(project_id, "Payment Engine V2", "production");
    n.flags = vec![(
        "release_payment_v2".into(),
        Some("payment_v2_canary".into()),
    )];
    n.policy = PolicySnapshot::default();
    let rel = create_release(pool, scope, &owner, n).await.unwrap();
    let id: Uuid = rel["id"].as_str().unwrap().parse().unwrap();
    let sys = Actor::System {
        label: "orchestrator",
    };
    apply_command(pool, scope, id, Command::Analyze, &owner, None)
        .await
        .unwrap();
    apply_command(pool, scope, id, Command::AnalysisComplete, &sys, None)
        .await
        .unwrap();
    apply_command(pool, scope, id, Command::Start, &owner, None)
        .await
        .unwrap();
    let stage: Uuid =
        sqlx::query("SELECT id FROM rollout_stages WHERE release_id = $1 AND position = 1")
            .bind(id)
            .fetch_one(pool)
            .await
            .unwrap()
            .get("id");
    sqlx::query("UPDATE rollout_stages SET status = 'active', window_started_at = now() - interval '10 minutes', window_closes_at = now() - interval '5 minutes' WHERE id = $1").bind(stage).execute(pool).await.unwrap();
    sqlx::query("UPDATE releases SET current_percentage = 1 WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO release_decisions (id, organization_id, release_id, stage_id, window_start, window_end, result, checks, sample_count, sufficient, policy_snapshot_hash, telemetry_source, evaluator_version, inputs_hash) \
         VALUES ($1,$2,$3,$4, now() - interval '10 minutes', now() - interval '5 minutes', 'pass', '[]'::jsonb, 1000, true, 'sha256:t', 'application', '1.0.0', $5)",
    )
    .bind(Uuid::now_v7())
    .bind(scope.id())
    .bind(id)
    .bind(stage)
    .bind(tag())
    .execute(pool)
    .await
    .unwrap();
    let a = approvals::request_stage_approval(pool, scope, id, Utc::now())
        .await
        .unwrap();
    (
        scope,
        id,
        a["approval_id"].as_str().unwrap().parse().unwrap(),
    )
}

#[tokio::test]
async fn the_sweep_expires_only_approvals_past_their_ttl() {
    let pool = pool().await;
    let (scope, release, approval) = pending_approval(&pool).await;

    // not yet due: the 86 400 s TTL has not elapsed
    let early = expire_approvals(&pool).await.unwrap();
    assert!(!early.organisations.eq(&0) || early.approvals_expired == 0);
    let st: String = sqlx::query("SELECT status FROM approvals WHERE id = $1")
        .bind(approval)
        .fetch_one(&pool)
        .await
        .unwrap()
        .get("status");
    assert_eq!(st, "pending");

    // age the approval beyond its TTL
    sqlx::query("UPDATE approvals SET requested_at = now() - interval '25 hours', expires_at = now() - interval '1 hour' WHERE id = $1").bind(approval).execute(&pool).await.unwrap();
    let r = expire_approvals(&pool).await.unwrap();
    assert!(r.approvals_expired >= 1);
    let st: String = sqlx::query("SELECT status FROM approvals WHERE id = $1")
        .bind(approval)
        .fetch_one(&pool)
        .await
        .unwrap()
        .get("status");
    assert_eq!(st, "expired");
    let rel = get_release(&pool, scope, release).await.unwrap();
    assert_eq!(
        rel["status"], "running",
        "an expired approval returns the release to running at its verified exposure"
    );
    assert_eq!(rel["current_percentage"], 1);
    assert_eq!(rel["stages"][1]["status"], "pending");
    // running it again changes nothing
    let again = expire_approvals(&pool).await.unwrap();
    assert_eq!(again.approvals_expired, 0);
    let _ = Duration::seconds(1);
}

#[tokio::test]
async fn only_the_leader_replica_runs_the_sweep() {
    let pool = pool().await;
    let redis = std::env::var("TEST_REDIS_URL").unwrap_or_else(|_| "redis://localhost:6379".into());
    let c = Coordination::connect(&redis, &format!("test-{}", tag()))
        .await
        .unwrap();
    assert!(c
        .try_lock("maintenance-leader", "replica-a", 5_000)
        .await
        .unwrap());
    assert_eq!(
        tick(&pool, &c, "replica-b").await.unwrap(),
        None,
        "follower does nothing"
    );
    assert!(c.unlock("maintenance-leader", "replica-a").await.unwrap());
    assert!(tick(&pool, &c, "replica-b").await.unwrap().is_some());
}
