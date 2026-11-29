//! Orchestrator behaviour against a real PostgreSQL (own database, so other suites' outbox events are
//! never consumed) with a scripted provider. The scripted provider exists only in this test file.
use async_trait::async_trait;
use domain::{Command, OrganizationScope, Role};
use integrations::flagsmith::{FlagProvider, ProviderError, SegmentView, WriteOutcome};
use persistence::audit::Actor;
use persistence::releases::{apply_command, create_release, get_release, NewRelease};
use persistence::{identity, projects};
use release_orchestrator::{Orchestrator, Tick};
use serde_json::json;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{PgPool, Row};
use std::str::FromStr;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

/// The outbox is global, so tests that drain it must not overlap.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn serial() -> tokio::sync::MutexGuard<'static, ()> {
    SERIAL.lock().await
}

#[derive(Clone, Copy)]
enum Mode {
    Ok,
    Mismatch,
    Unavailable,
}

struct Scripted {
    mode: Mutex<Mode>,
    writes: Mutex<Vec<(i64, i64, u8)>>,
}

impl Scripted {
    fn new(mode: Mode) -> Arc<Self> {
        Arc::new(Self {
            mode: Mutex::new(mode),
            writes: Mutex::new(vec![]),
        })
    }
}

#[async_trait]
impl FlagProvider for Scripted {
    async fn read_segment(
        &self,
        project_id: i64,
        segment_id: i64,
    ) -> Result<SegmentView, ProviderError> {
        Ok(SegmentView {
            id: segment_id,
            name: "payment_v2_canary".into(),
            project: project_id,
            rules: json!([]),
            percentage: Some(0),
        })
    }
    async fn find_segment_id(
        &self,
        _project_id: i64,
        name: &str,
    ) -> Result<Option<i64>, ProviderError> {
        Ok((name == "payment_v2_canary").then_some(1_209_866))
    }
    async fn set_segment_percentage(
        &self,
        project_id: i64,
        segment_id: i64,
        percentage: u8,
    ) -> Result<WriteOutcome, ProviderError> {
        self.writes
            .lock()
            .unwrap()
            .push((project_id, segment_id, percentage));
        match *self.mode.lock().unwrap() {
            Mode::Ok => Ok(WriteOutcome {
                desired: percentage,
                observed: percentage,
                no_op: false,
                verified: true,
            }),
            Mode::Mismatch => Err(ProviderError::VerificationMismatch {
                desired: percentage,
                observed: Some(0),
            }),
            Mode::Unavailable => Err(ProviderError::Unavailable(503)),
        }
    }
}

async fn pool() -> PgPool {
    let url = std::env::var("TEST_DATABASE_URL")
        .unwrap_or_else(|_| "postgres://releasemind:releasemind@localhost:5432/releasemind".into());
    let base = PgConnectOptions::from_str(&url).unwrap();
    let admin = PgPoolOptions::new()
        .max_connections(1)
        .connect_with(base.clone())
        .await
        .expect("run `docker compose up -d`");
    let _ = sqlx::query("CREATE DATABASE rm_orchestrator_test")
        .execute(&admin)
        .await; // exists is fine
    let pool = PgPoolOptions::new()
        .max_connections(4)
        .connect_with(base.database("rm_orchestrator_test"))
        .await
        .unwrap();
    persistence::MIGRATOR.run(&pool).await.unwrap();
    pool
}

fn tag() -> String {
    Uuid::new_v4().simple().to_string()[..10].to_string()
}

struct World {
    pool: PgPool,
    scope: OrganizationScope,
    owner: Actor,
    project_id: Uuid,
}

async fn world(flagsmith_project: bool) -> World {
    let pool = pool().await;
    let uid = identity::upsert_user(
        &pool,
        &format!("user_{}", tag()),
        "owner@example.test",
        Some("owner"),
    )
    .await
    .unwrap()
    .id;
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
    if flagsmith_project {
        sqlx::query("UPDATE projects SET settings = jsonb_build_object('flagsmith_project_id', 57058) WHERE id = $1").bind(project_id).execute(&pool).await.unwrap();
    }
    World {
        pool,
        scope,
        owner,
        project_id,
    }
}

/// Creates the canonical release and moves it to `ready` through the real outbox path.
async fn ready_release(w: &World, orch: &Orchestrator<Scripted>) -> Uuid {
    let mut n = NewRelease::with_defaults(w.project_id, "Payment Engine V2", "production");
    n.flags = vec![(
        "release_payment_v2".into(),
        Some("payment_v2_canary".into()),
    )];
    let rel = create_release(&w.pool, w.scope, &w.owner, n).await.unwrap();
    let id: Uuid = rel["id"].as_str().unwrap().parse().unwrap();
    apply_command(&w.pool, w.scope, id, Command::Analyze, &w.owner, None)
        .await
        .unwrap();
    drain(orch).await;
    id
}

async fn drain(orch: &Orchestrator<Scripted>) -> Tick {
    let mut total = Tick::default();
    for _ in 0..10 {
        let t = orch.run_once().await.unwrap();
        if t.claimed == 0 {
            break;
        }
        total.claimed += t.claimed;
        total.completed += t.completed;
        total.retried += t.retried;
        total.dead_lettered += t.dead_lettered;
    }
    total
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
async fn analysis_event_makes_a_release_ready_and_unknown_risk_is_not_invented() {
    let _guard = serial().await;
    let w = world(true).await;
    let orch = Orchestrator::new(w.pool.clone(), Scripted::new(Mode::Ok), "t1");
    let id = ready_release(&w, &orch).await;
    let r = get_release(&w.pool, w.scope, id).await.unwrap();
    assert_eq!(r["status"], "ready");
    assert!(
        r["risk_level"].is_null(),
        "no linked changes: risk must stay unknown, not low"
    );
    assert_eq!(r["risk_signals"]["degraded"], true);
    assert_eq!(count(&w.pool, "SELECT count(*) AS c FROM audit_logs WHERE release_id = $1 AND action = 'release.analysis.completed'", id).await, 1);
}

#[tokio::test]
async fn start_applies_stage_one_only_after_a_verified_provider_read() {
    let _guard = serial().await;
    let w = world(true).await;
    let provider = Scripted::new(Mode::Ok);
    let orch = Orchestrator::new(w.pool.clone(), provider.clone(), "t2");
    let id = ready_release(&w, &orch).await;
    apply_command(&w.pool, w.scope, id, Command::Start, &w.owner, None)
        .await
        .unwrap();
    // before the orchestrator runs, exposure is still 0 and the stage only authorised
    let before = get_release(&w.pool, w.scope, id).await.unwrap();
    assert_eq!(
        (
            before["current_percentage"].as_i64(),
            before["stages"][0]["status"].as_str()
        ),
        (Some(0), Some("authorized"))
    );

    drain(&orch).await;
    assert_eq!(
        provider.writes.lock().unwrap().as_slice(),
        [(57058, 1_209_866, 1)]
    );
    let after = get_release(&w.pool, w.scope, id).await.unwrap();
    assert_eq!(
        (
            after["status"].as_str(),
            after["current_percentage"].as_i64(),
            after["stages"][0]["status"].as_str()
        ),
        (Some("running"), Some(1), Some("active"))
    );
    let op = sqlx::query("SELECT status, verified_at IS NOT NULL AS verified, observed_state FROM release_operations WHERE release_id = $1").bind(id).fetch_one(&w.pool).await.unwrap();
    assert_eq!(
        (op.get::<String, _>("status"), op.get::<bool, _>("verified")),
        ("applied".to_string(), true)
    );
    assert_eq!(count(&w.pool, "SELECT count(*) AS c FROM audit_logs WHERE release_id = $1 AND action = 'flagsmith.state.verified'", id).await, 1);
    assert_eq!(count(&w.pool, "SELECT count(*) AS c FROM outbox_events WHERE aggregate_id = (SELECT current_stage_id FROM releases WHERE id = $1) AND event_type = 'rollout.stage.activated'", id).await, 1);
    // segment id resolved by name was cached
    assert_eq!(count(&w.pool, "SELECT count(*) AS c FROM release_flags WHERE release_id = $1 AND segment_id = 1209866", id).await, 1);
}

#[tokio::test]
async fn redelivery_of_the_same_event_has_no_second_effect() {
    let _guard = serial().await;
    let w = world(true).await;
    let provider = Scripted::new(Mode::Ok);
    let orch = Orchestrator::new(w.pool.clone(), provider.clone(), "t3");
    let id = ready_release(&w, &orch).await;
    apply_command(&w.pool, w.scope, id, Command::Start, &w.owner, None)
        .await
        .unwrap();
    drain(&orch).await;
    sqlx::query("INSERT INTO outbox_events (id, event_type, aggregate_type, aggregate_id, organization_id, payload, correlation_id) VALUES ($1,'rollout.stage.authorized','release',$2,$3,$4,$5)")
        .bind(Uuid::now_v7()).bind(id).bind(w.scope.id()).bind(json!({ "release_id": id })).bind(Uuid::now_v7()).execute(&w.pool).await.unwrap();
    drain(&orch).await;
    assert_eq!(
        provider.writes.lock().unwrap().len(),
        1,
        "no second provider write"
    );
    assert_eq!(
        count(
            &w.pool,
            "SELECT count(*) AS c FROM release_operations WHERE release_id = $1",
            id
        )
        .await,
        1
    );
}

#[tokio::test]
async fn verification_mismatch_fails_the_stage_pauses_the_release_and_opens_an_incident() {
    let _guard = serial().await;
    let w = world(true).await;
    let orch = Orchestrator::new(w.pool.clone(), Scripted::new(Mode::Mismatch), "t4");
    let id = ready_release(&w, &orch).await;
    apply_command(&w.pool, w.scope, id, Command::Start, &w.owner, None)
        .await
        .unwrap();
    let t = drain(&orch).await;
    assert_eq!(
        (t.retried, t.dead_lettered),
        (0, 0),
        "a mismatch is permanent, not retried"
    );
    let r = get_release(&w.pool, w.scope, id).await.unwrap();
    assert_eq!(
        (
            r["status"].as_str(),
            r["current_percentage"].as_i64(),
            r["stages"][0]["status"].as_str()
        ),
        (Some("paused"), Some(0), Some("failed"))
    );
    let op = sqlx::query("SELECT status, error_code FROM release_operations WHERE release_id = $1")
        .bind(id)
        .fetch_one(&w.pool)
        .await
        .unwrap();
    assert_eq!(
        (
            op.get::<String, _>("status"),
            op.get::<String, _>("error_code")
        ),
        ("failed".to_string(), "verification_mismatch".to_string())
    );
    let inc = sqlx::query("SELECT trigger, severity FROM incidents WHERE release_id = $1")
        .bind(id)
        .fetch_one(&w.pool)
        .await
        .unwrap();
    assert_eq!(inc.get::<String, _>("trigger"), "verification_failure");
    assert_eq!(count(&w.pool, "SELECT count(*) AS c FROM audit_logs WHERE release_id = $1 AND action = 'verification.failed'", id).await, 1);
}

#[tokio::test]
async fn provider_outage_retries_with_backoff_then_pauses_instead_of_guessing() {
    let _guard = serial().await;
    let w = world(true).await;
    let provider = Scripted::new(Mode::Unavailable);
    let orch = Orchestrator::new(w.pool.clone(), provider.clone(), "t5");
    let id = ready_release(&w, &orch).await;
    apply_command(&w.pool, w.scope, id, Command::Start, &w.owner, None)
        .await
        .unwrap();

    let t = drain(&orch).await;
    assert_eq!((t.retried, t.completed), (1, 0));
    let mid = get_release(&w.pool, w.scope, id).await.unwrap();
    assert_eq!(
        mid["status"], "running",
        "an outage alone does not pause or advance"
    );
    assert_eq!(mid["current_percentage"], 0);
    // backoff: the event is not due yet, so an immediate tick claims nothing
    assert_eq!(drain(&orch).await.claimed, 0);

    // attempts 2..=5: make the event due each time
    for _ in 2..=5 {
        sqlx::query("UPDATE outbox_events SET available_at = now() WHERE aggregate_id = $1 AND event_type = 'rollout.stage.authorized' AND dispatched_at IS NULL")
            .bind(id).execute(&w.pool).await.unwrap();
        drain(&orch).await;
    }
    assert_eq!(provider.writes.lock().unwrap().len(), 5);
    let end = get_release(&w.pool, w.scope, id).await.unwrap();
    assert_eq!(
        (end["status"].as_str(), end["current_percentage"].as_i64()),
        (Some("paused"), Some(0))
    );
    assert_eq!(
        count(
            &w.pool,
            "SELECT count(*) AS c FROM incidents WHERE release_id = $1",
            id
        )
        .await,
        1
    );
}

#[tokio::test]
async fn an_unmapped_project_fails_loudly_and_never_calls_the_provider() {
    let _guard = serial().await;
    let w = world(false).await;
    let provider = Scripted::new(Mode::Ok);
    let orch = Orchestrator::new(w.pool.clone(), provider.clone(), "t6");
    let id = ready_release(&w, &orch).await;
    apply_command(&w.pool, w.scope, id, Command::Start, &w.owner, None)
        .await
        .unwrap();
    drain(&orch).await;
    assert!(provider.writes.lock().unwrap().is_empty());
    let r = get_release(&w.pool, w.scope, id).await.unwrap();
    assert_eq!(
        (r["status"].as_str(), r["stages"][0]["status"].as_str()),
        (Some("paused"), Some("failed"))
    );
}

#[tokio::test]
async fn two_workers_claim_disjoint_events() {
    let _guard = serial().await;
    let w = world(true).await;
    for _ in 0..6 {
        sqlx::query("INSERT INTO outbox_events (id, event_type, aggregate_type, aggregate_id, organization_id, payload, correlation_id) VALUES ($1,'noop.test','release',$2,$3,'{}',$4)")
            .bind(Uuid::now_v7()).bind(Uuid::now_v7()).bind(w.scope.id()).bind(Uuid::now_v7()).execute(&w.pool).await.unwrap();
    }
    let (a, b) = tokio::join!(
        persistence::outbox::claim(&w.pool, "a", 3, 60),
        persistence::outbox::claim(&w.pool, "b", 3, 60)
    );
    let (a, b) = (a.unwrap(), b.unwrap());
    assert!(
        a.iter().all(|x| !b.iter().any(|y| y.id == x.id)),
        "claims must not overlap"
    );
    for e in a.iter().chain(b.iter()) {
        persistence::outbox::complete(&w.pool, e.id).await.unwrap();
    }
}
async fn running_release(w: &World, orch: &Orchestrator<Scripted>) -> Uuid {
    let id = ready_release(w, orch).await;
    apply_command(&w.pool, w.scope, id, Command::Start, &w.owner, None)
        .await
        .unwrap();
    drain(orch).await;
    id
}
#[tokio::test]
async fn rollback_at_stage_one_writes_zero_verifies_and_ends_rolled_back() {
    let _guard = serial().await;
    let w = world(true).await;
    let provider = Scripted::new(Mode::Ok);
    let orch = Orchestrator::new(w.pool.clone(), provider.clone(), "t-rb1");
    let id = running_release(&w, &orch).await;
    apply_command(
        &w.pool,
        w.scope,
        id,
        Command::RollbackAuthorized,
        &w.owner,
        Some("P95 regression in the canary segment"),
    )
    .await
    .unwrap();
    assert_eq!(
        get_release(&w.pool, w.scope, id).await.unwrap()["status"],
        "rolling_back"
    );
    drain(&orch).await;
    // stage 1 has no previous verified stage: split goes to 0 % (ADR-026)
    assert_eq!(
        provider.writes.lock().unwrap().last().copied(),
        Some((57058, 1_209_866, 0))
    );
    let r = get_release(&w.pool, w.scope, id).await.unwrap();
    assert_eq!(
        (r["status"].as_str(), r["current_percentage"].as_i64()),
        (Some("rolled_back"), Some(0))
    );
    assert_eq!(r["stages"][0]["status"], "rolled_back");
    let op = sqlx::query("SELECT status, desired_state FROM release_operations WHERE release_id = $1 AND operation_type = 'rollback'").bind(id).fetch_one(&w.pool).await.unwrap();
    assert_eq!(op.get::<String, _>("status"), "applied");
    assert_eq!(
        op.get::<serde_json::Value, _>("desired_state")["substituted_for_disable_feature"],
        true
    );
    // terminal: the project can open a new release
    assert_eq!(count(&w.pool, "SELECT count(*) AS c FROM releases WHERE id = $1 AND completed_at IS NOT NULL OR (id = $1 AND status = 'rolled_back')", id).await, 1);
}
#[tokio::test]
async fn rollback_redelivery_writes_once() {
    let _guard = serial().await;
    let w = world(true).await;
    let provider = Scripted::new(Mode::Ok);
    let orch = Orchestrator::new(w.pool.clone(), provider.clone(), "t-rb2");
    let id = running_release(&w, &orch).await;
    apply_command(
        &w.pool,
        w.scope,
        id,
        Command::RollbackAuthorized,
        &w.owner,
        Some("operator requested rollback"),
    )
    .await
    .unwrap();
    drain(&orch).await;
    let writes = provider.writes.lock().unwrap().len();
    sqlx::query("INSERT INTO outbox_events (id, event_type, aggregate_type, aggregate_id, organization_id, payload, correlation_id) VALUES ($1,'release.rollback.requested','release',$2,$3,$4,$5)")
        .bind(Uuid::now_v7()).bind(id).bind(w.scope.id()).bind(json!({ "release_id": id })).bind(Uuid::now_v7()).execute(&w.pool).await.unwrap();
    drain(&orch).await;
    assert_eq!(
        provider.writes.lock().unwrap().len(),
        writes,
        "no second rollback write"
    );
}
#[tokio::test]
async fn rollback_verification_mismatch_fails_the_release_and_opens_an_incident() {
    let _guard = serial().await;
    let w = world(true).await;
    let provider = Scripted::new(Mode::Ok);
    let orch = Orchestrator::new(w.pool.clone(), provider.clone(), "t-rb3");
    let id = running_release(&w, &orch).await;
    *provider.mode.lock().unwrap() = Mode::Mismatch;
    apply_command(
        &w.pool,
        w.scope,
        id,
        Command::RollbackAuthorized,
        &w.owner,
        Some("operator requested rollback"),
    )
    .await
    .unwrap();
    drain(&orch).await;
    let r = get_release(&w.pool, w.scope, id).await.unwrap();
    assert_eq!(
        r["status"], "failed",
        "a rollback that cannot be verified is failed, never rolled_back"
    );
    assert_eq!(
        r["current_percentage"].as_i64(),
        Some(1),
        "exposure stays at the last verified value"
    );
    assert_eq!(count(&w.pool, "SELECT count(*) AS c FROM incidents WHERE release_id = $1 AND trigger = 'verification_failure' AND trigger_check = 'rollback'", id).await, 1);
}
