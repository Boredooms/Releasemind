//! Telemetry pipeline against a real PostgreSQL: ingest, windows, decisions and what they trigger.
use chrono::{DateTime, Duration, Utc};
use domain::policy::PolicySnapshot;
use domain::{Command, OrganizationScope, Role};
use persistence::audit::Actor;
use persistence::releases::{apply_command, create_release, get_release, NewRelease};
use persistence::telemetry::{self, CloseConfig, CloseOutcome, IncomingEvent, KeyError};
use persistence::{identity, projects};
use serde_json::json;
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};
use uuid::Uuid;

const SALT: &str = "test-identity-salt";
const NOT_PROD: CloseConfig = CloseConfig { production: false };
const PROD: CloseConfig = CloseConfig { production: true };

async fn pool() -> PgPool {
    let url = std::env::var("TEST_DATABASE_URL")
        .unwrap_or_else(|_| "postgres://releasemind:releasemind@localhost:5432/releasemind".into());
    let pool = PgPoolOptions::new()
        .max_connections(4)
        .connect(&url)
        .await
        .expect("run `docker compose up -d`");
    persistence::MIGRATOR.run(&pool).await.expect("migrations");
    pool
}

/// PostgreSQL stores microseconds; the test must hand the closer exactly what the database holds.
fn micros(t: DateTime<Utc>) -> DateTime<Utc> {
    DateTime::from_timestamp_micros(t.timestamp_micros()).unwrap()
}

fn tag() -> String {
    Uuid::new_v4().simple().to_string()[..10].to_string()
}

struct World {
    pool: PgPool,
    scope: OrganizationScope,
    owner: Actor,
    project_id: Uuid,
    auth: telemetry::ApiKeyAuth,
}

async fn world(business_metric: Option<&str>) -> World {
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
    if let Some(b) = business_metric {
        sqlx::query("UPDATE projects SET settings = jsonb_build_object('business_metric', $2::text) WHERE id = $1").bind(project_id).bind(b).execute(&pool).await.unwrap();
    }
    let (_, key) = telemetry::create_api_key(&pool, scope, &owner, project_id, "ci")
        .await
        .unwrap();
    let auth = telemetry::authenticate(&pool, &key).await.unwrap().unwrap();
    World {
        pool,
        scope,
        owner,
        project_id,
        auth,
    }
}

/// Running release whose stage 1 is `active` with a window that closed one second ago.
async fn active_release(
    w: &World,
    policy: PolicySnapshot,
) -> (Uuid, Uuid, DateTime<Utc>, DateTime<Utc>) {
    let mut n = NewRelease::with_defaults(
        w.project_id,
        &format!("Payment Engine V2 {}", tag()),
        "production",
    );
    n.flags = vec![(
        "release_payment_v2".into(),
        Some("payment_v2_canary".into()),
    )];
    n.policy = policy;
    let rel = create_release(&w.pool, w.scope, &w.owner, n).await.unwrap();
    let id: Uuid = rel["id"].as_str().unwrap().parse().unwrap();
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
    let stage: Uuid =
        sqlx::query("SELECT id FROM rollout_stages WHERE release_id = $1 AND position = 1")
            .bind(id)
            .fetch_one(&w.pool)
            .await
            .unwrap()
            .get("id");
    let start = micros(Utc::now() - Duration::seconds(290));
    let close = micros(Utc::now() - Duration::seconds(1));
    sqlx::query("UPDATE rollout_stages SET status = 'active', activated_at = now(), window_started_at = $2, window_closes_at = $3 WHERE id = $1").bind(stage).bind(start).bind(close).execute(&w.pool).await.unwrap();
    sqlx::query("UPDATE releases SET current_percentage = 1 WHERE id = $1")
        .bind(id)
        .execute(&w.pool)
        .await
        .unwrap();
    (id, stage, start, close)
}

fn event(release: Uuid, i: usize, ty: &str, ok: bool, lat: i64, source: &str) -> IncomingEvent {
    IncomingEvent {
        event_id: Uuid::now_v7(),
        event_type: ty.into(),
        release_id: Some(release),
        identity_id: Some(format!("user_{i}")),
        variant: Some("treatment".into()),
        feature_key: Some("release_payment_v2".into()),
        latency_ms: Some(lat),
        success: ok,
        occurred_at: Utc::now() - Duration::seconds(100),
        source: Some(source.into()),
        attributes: None,
    }
}

/// 1 000 events. `failures` payment failures; 950 latencies at `p95`, the rest above it.
fn batch(release: Uuid, failures: usize, p95: i64, source: &str) -> Vec<IncomingEvent> {
    (0..1000)
        .map(|i| {
            let failed = i < failures;
            let lat = if i < 950 { p95 } else { p95 + 20 + i as i64 };
            event(
                release,
                i,
                if failed {
                    "payment.failed"
                } else {
                    "payment.completed"
                },
                !failed,
                lat,
                source,
            )
        })
        .collect()
}

async fn send(w: &World, events: Vec<IncomingEvent>) {
    for chunk in events.chunks(500) {
        let r = telemetry::ingest(&w.pool, w.auth, SALT, chunk.to_vec(), Utc::now())
            .await
            .unwrap();
        assert_eq!(r.rejected, 0, "{:?}", r.errors);
    }
}

fn due(
    w: &World,
    release: Uuid,
    stage: Uuid,
    start: DateTime<Utc>,
    close: DateTime<Utc>,
) -> telemetry::DueWindow {
    telemetry::DueWindow {
        organization_id: w.scope.id(),
        release_id: release,
        stage_id: stage,
        window_started_at: start,
        window_closes_at: close,
    }
}

async fn count(pool: &PgPool, sql: &str, id: Uuid) -> i64 {
    sqlx::query(sql)
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
        .get("c")
}

fn closed(o: CloseOutcome) -> (String, String, &'static str) {
    match o {
        CloseOutcome::Closed {
            result,
            reason,
            action,
        } => (result, reason, action),
        CloseOutcome::Skipped => panic!("window unexpectedly skipped"),
    }
}

#[tokio::test]
async fn healthy_window_passes_and_requests_approval_for_the_next_stage() {
    let w = world(Some("payment.failed")).await;
    let (id, stage, s, c) = active_release(&w, PolicySnapshot::default()).await;
    send(&w, batch(id, 8, 280, "application")).await;
    let out = closed(
        telemetry::close_window(&w.pool, &due(&w, id, stage, s, c), NOT_PROD, Utc::now())
            .await
            .unwrap(),
    );
    assert_eq!(
        out,
        (
            "pass".into(),
            "all_checks_passed".into(),
            "approval_requested"
        )
    );

    let win = sqlx::query("SELECT count_total, count_success, error_rate::float8 AS er, payment_failure_rate::float8 AS pfr, p95_latency_ms, sufficient, decision, source FROM telemetry_windows WHERE release_id = $1").bind(id).fetch_one(&w.pool).await.unwrap();
    assert_eq!(
        (
            win.get::<i32, _>("count_total"),
            win.get::<i32, _>("count_success")
        ),
        (1000, 992)
    );
    assert!(
        (win.get::<f64, _>("er") - 0.8).abs() < 1e-6
            && (win.get::<f64, _>("pfr") - 0.8).abs() < 1e-6
    );
    assert_eq!(
        (
            win.get::<i32, _>("p95_latency_ms"),
            win.get::<bool, _>("sufficient"),
            win.get::<String, _>("decision"),
            win.get::<String, _>("source")
        ),
        (280, true, "pass".to_string(), "application".to_string())
    );
    assert_eq!(
        get_release(&w.pool, w.scope, id).await.unwrap()["status"],
        "awaiting_approval"
    );
    assert_eq!(
        count(
            &w.pool,
            "SELECT count(*) AS c FROM approvals WHERE release_id = $1 AND status = 'pending'",
            id
        )
        .await,
        1
    );
    assert_eq!(count(&w.pool, "SELECT count(*) AS c FROM audit_logs WHERE release_id = $1 AND action = 'decision.created'", id).await, 1);
    // the stored decision carries all four checks and a recomputable hash
    let d = sqlx::query("SELECT checks, inputs_hash, evaluator_version FROM release_decisions WHERE release_id = $1").bind(id).fetch_one(&w.pool).await.unwrap();
    assert_eq!(
        d.get::<serde_json::Value, _>("checks")
            .as_array()
            .unwrap()
            .len(),
        4
    );
    assert!(d.get::<String, _>("inputs_hash").starts_with("sha256:"));
}

#[tokio::test]
async fn regression_window_blocks_pauses_the_release_and_opens_one_incident() {
    let w = world(Some("payment.failed")).await;
    let (id, stage, s, c) = active_release(&w, PolicySnapshot::default()).await;
    send(&w, batch(id, 24, 620, "application")).await;
    let out = closed(
        telemetry::close_window(&w.pool, &due(&w, id, stage, s, c), NOT_PROD, Utc::now())
            .await
            .unwrap(),
    );
    assert_eq!(out, ("block".into(), "threshold_exceeded".into(), "paused"));
    let r = get_release(&w.pool, w.scope, id).await.unwrap();
    assert_eq!(
        (r["status"].as_str(), r["current_percentage"].as_i64()),
        (Some("paused"), Some(1)),
        "pausing never changes exposure"
    );
    let inc = sqlx::query(
        "SELECT trigger, trigger_check, exposure_at_trigger FROM incidents WHERE release_id = $1",
    )
    .bind(id)
    .fetch_one(&w.pool)
    .await
    .unwrap();
    assert_eq!(
        (
            inc.get::<String, _>("trigger"),
            inc.get::<Option<i16>, _>("exposure_at_trigger")
        ),
        ("guardrail_block".to_string(), Some(1))
    );
    assert_eq!(
        count(
            &w.pool,
            "SELECT count(*) AS c FROM approvals WHERE release_id = $1",
            id
        )
        .await,
        0,
        "a blocked window never asks for approval"
    );
}

#[tokio::test]
async fn too_few_samples_is_unknown_and_changes_nothing_but_the_window() {
    let w = world(Some("payment.failed")).await;
    let (id, stage, s, c) = active_release(&w, PolicySnapshot::default()).await;
    send(
        &w,
        batch(id, 0, 280, "application")
            .into_iter()
            .take(99)
            .collect(),
    )
    .await;
    let out = closed(
        telemetry::close_window(&w.pool, &due(&w, id, stage, s, c), NOT_PROD, Utc::now())
            .await
            .unwrap(),
    );
    assert_eq!(
        out,
        ("unknown".into(), "insufficient_samples".into(), "recorded")
    );
    assert_eq!(
        get_release(&w.pool, w.scope, id).await.unwrap()["status"],
        "running"
    );
    assert_eq!(
        count(
            &w.pool,
            "SELECT count(*) AS c FROM approvals WHERE release_id = $1",
            id
        )
        .await,
        0
    );
    // the next window starts where this one ended
    let st = sqlx::query("SELECT window_started_at FROM rollout_stages WHERE id = $1")
        .bind(stage)
        .fetch_one(&w.pool)
        .await
        .unwrap();
    assert_eq!(
        st.get::<DateTime<Utc>, _>("window_started_at")
            .timestamp_millis(),
        c.timestamp_millis()
    );
}

#[tokio::test]
async fn an_empty_window_is_a_visible_gap_with_null_rates_not_zeros() {
    let w = world(Some("payment.failed")).await;
    let (id, stage, s, c) = active_release(&w, PolicySnapshot::default()).await;
    let out = closed(
        telemetry::close_window(&w.pool, &due(&w, id, stage, s, c), NOT_PROD, Utc::now())
            .await
            .unwrap(),
    );
    assert_eq!(out.0, "unknown");
    let win = sqlx::query("SELECT count_total, error_rate::float8 AS er, payment_failure_rate::float8 AS pfr, p95_latency_ms, sufficient FROM telemetry_windows WHERE release_id = $1").bind(id).fetch_one(&w.pool).await.unwrap();
    assert_eq!(win.get::<i32, _>("count_total"), 0);
    assert!(
        win.get::<Option<f64>, _>("er").is_none() && win.get::<Option<f64>, _>("pfr").is_none(),
        "no events means no rates, not zero"
    );
    assert!(win.get::<Option<i32>, _>("p95_latency_ms").is_none());
    assert!(!win.get::<bool, _>("sufficient"));
}

#[tokio::test]
async fn synthetic_evidence_is_refused_in_production_but_usable_elsewhere() {
    let w = world(Some("payment.failed")).await;
    let (id, stage, s, c) = active_release(&w, PolicySnapshot::default()).await;
    send(&w, batch(id, 8, 280, "synthetic")).await;
    let out = closed(
        telemetry::close_window(&w.pool, &due(&w, id, stage, s, c), PROD, Utc::now())
            .await
            .unwrap(),
    );
    assert_eq!(
        out,
        (
            "unknown".into(),
            "synthetic_in_production".into(),
            "recorded"
        )
    );
    assert_eq!(
        get_release(&w.pool, w.scope, id).await.unwrap()["status"],
        "running",
        "synthetic data can never advance a production stage"
    );
    assert_eq!(
        count(
            &w.pool,
            "SELECT count(*) AS c FROM approvals WHERE release_id = $1",
            id
        )
        .await,
        0
    );

    let w2 = world(Some("payment.failed")).await;
    let (id2, stage2, s2, c2) = active_release(&w2, PolicySnapshot::default()).await;
    send(&w2, batch(id2, 8, 280, "synthetic")).await;
    let out2 = closed(
        telemetry::close_window(
            &w2.pool,
            &due(&w2, id2, stage2, s2, c2),
            NOT_PROD,
            Utc::now(),
        )
        .await
        .unwrap(),
    );
    assert_eq!(
        out2.0, "pass",
        "outside production the demo works end to end"
    );
    let src: String = sqlx::query("SELECT source FROM telemetry_windows WHERE release_id = $1")
        .bind(id2)
        .fetch_one(&w2.pool)
        .await
        .unwrap()
        .get("source");
    assert_eq!(src, "synthetic", "and the window is labelled");
}

#[tokio::test]
async fn without_a_business_metric_mapping_payment_failure_is_unknown() {
    let w = world(None).await;
    let (id, stage, s, c) = active_release(&w, PolicySnapshot::default()).await;
    send(&w, batch(id, 8, 280, "application")).await;
    let out = closed(
        telemetry::close_window(&w.pool, &due(&w, id, stage, s, c), NOT_PROD, Utc::now())
            .await
            .unwrap(),
    );
    assert_eq!(
        (out.0.as_str(), out.1.as_str()),
        ("unknown", "metric_missing")
    );
}

#[tokio::test]
async fn evidence_older_than_two_windows_is_stale_and_unknown() {
    let w = world(Some("payment.failed")).await;
    let (id, stage, s, c) = active_release(&w, PolicySnapshot::default()).await;
    send(&w, batch(id, 8, 280, "application")).await;
    let late = c + Duration::seconds(2 * 300 + 1);
    let out = closed(
        telemetry::close_window(&w.pool, &due(&w, id, stage, s, c), NOT_PROD, late)
            .await
            .unwrap(),
    );
    assert_eq!(out.1, "stale_evidence");
}

#[tokio::test]
async fn closing_the_same_window_twice_has_one_effect() {
    let w = world(Some("payment.failed")).await;
    let (id, stage, s, c) = active_release(&w, PolicySnapshot::default()).await;
    send(&w, batch(id, 8, 280, "application")).await;
    let d = due(&w, id, stage, s, c);
    assert!(matches!(
        telemetry::close_window(&w.pool, &d, NOT_PROD, Utc::now())
            .await
            .unwrap(),
        CloseOutcome::Closed { .. }
    ));
    assert_eq!(
        telemetry::close_window(&w.pool, &d, NOT_PROD, Utc::now())
            .await
            .unwrap(),
        CloseOutcome::Skipped
    );
    assert_eq!(
        count(
            &w.pool,
            "SELECT count(*) AS c FROM telemetry_windows WHERE release_id = $1",
            id
        )
        .await,
        1
    );
    assert_eq!(
        count(
            &w.pool,
            "SELECT count(*) AS c FROM release_decisions WHERE release_id = $1",
            id
        )
        .await,
        1
    );
}

/// Simulates the passage of time: the stage's next window is rewound so it is due now, and returns it.
async fn next_window(w: &World, release: Uuid, stage: Uuid) -> telemetry::DueWindow {
    let start = micros(Utc::now() - Duration::seconds(290));
    let close = micros(Utc::now() - Duration::seconds(1));
    sqlx::query(
        "UPDATE rollout_stages SET window_started_at = $2, window_closes_at = $3 WHERE id = $1",
    )
    .bind(stage)
    .bind(start)
    .bind(close)
    .execute(&w.pool)
    .await
    .unwrap();
    due(w, release, stage, start, close)
}

fn auto_policy() -> PolicySnapshot {
    PolicySnapshot {
        auto_advance: true,
        approval_required_for_every_stage: false,
        ..PolicySnapshot::default()
    }
}

#[tokio::test]
async fn auto_advance_needs_two_consecutive_passing_windows_and_never_asks_for_approval() {
    let w = world(Some("payment.failed")).await;
    let (id, stage, s, c) = active_release(&w, auto_policy()).await;
    send(&w, batch(id, 8, 280, "application")).await;
    let first = closed(
        telemetry::close_window(&w.pool, &due(&w, id, stage, s, c), NOT_PROD, Utc::now())
            .await
            .unwrap(),
    );
    assert_eq!(
        first,
        (
            "pass".into(),
            "all_checks_passed".into(),
            "pass_streak_building"
        ),
        "one pass is not enough"
    );
    assert_eq!(
        get_release(&w.pool, w.scope, id).await.unwrap()["stages"][1]["status"],
        "pending"
    );

    let d2 = next_window(&w, id, stage).await;
    send(&w, batch(id, 8, 280, "application")).await;
    let second = closed(
        telemetry::close_window(&w.pool, &d2, NOT_PROD, Utc::now())
            .await
            .unwrap(),
    );
    assert_eq!(second.2, "auto_advanced");
    let r = get_release(&w.pool, w.scope, id).await.unwrap();
    assert_eq!(
        (
            r["status"].as_str(),
            r["target_percentage"].as_i64(),
            r["stages"][1]["status"].as_str()
        ),
        (Some("running"), Some(5), Some("authorized"))
    );
    assert_eq!(
        count(
            &w.pool,
            "SELECT count(*) AS c FROM approvals WHERE release_id = $1",
            id
        )
        .await,
        0
    );
    assert_eq!(count(&w.pool, "SELECT count(*) AS c FROM outbox_events WHERE aggregate_id = $1 AND event_type = 'rollout.stage.authorized'", id).await, 2, "start + auto-advance");
}

#[tokio::test]
async fn an_unknown_window_resets_the_pass_streak() {
    let w = world(Some("payment.failed")).await;
    let (id, stage, s, c) = active_release(&w, auto_policy()).await;
    send(&w, batch(id, 8, 280, "application")).await;
    assert_eq!(
        closed(
            telemetry::close_window(&w.pool, &due(&w, id, stage, s, c), NOT_PROD, Utc::now())
                .await
                .unwrap()
        )
        .2,
        "pass_streak_building"
    );
    // an empty window: unknown, which breaks the run
    let d2 = next_window(&w, id, stage).await;
    sqlx::query("DELETE FROM telemetry_events WHERE release_id = $1")
        .bind(id)
        .execute(&w.pool)
        .await
        .unwrap();
    assert_eq!(
        closed(
            telemetry::close_window(&w.pool, &d2, NOT_PROD, Utc::now())
                .await
                .unwrap()
        )
        .0,
        "unknown"
    );
    // the next pass starts a new streak of one
    let d3 = next_window(&w, id, stage).await;
    send(&w, batch(id, 8, 280, "application")).await;
    assert_eq!(
        closed(
            telemetry::close_window(&w.pool, &d3, NOT_PROD, Utc::now())
                .await
                .unwrap()
        )
        .2,
        "pass_streak_building"
    );
    assert_eq!(
        get_release(&w.pool, w.scope, id).await.unwrap()["stages"][1]["status"],
        "pending"
    );
    // and only a second consecutive pass advances
    let d4 = next_window(&w, id, stage).await;
    send(&w, batch(id, 8, 280, "application")).await;
    assert_eq!(
        closed(
            telemetry::close_window(&w.pool, &d4, NOT_PROD, Utc::now())
                .await
                .unwrap()
        )
        .2,
        "auto_advanced"
    );
}

#[tokio::test]
async fn a_single_failing_window_blocks_even_in_the_middle_of_a_streak() {
    let w = world(Some("payment.failed")).await;
    let (id, stage, s, c) = active_release(&w, auto_policy()).await;
    send(&w, batch(id, 8, 280, "application")).await;
    assert_eq!(
        closed(
            telemetry::close_window(&w.pool, &due(&w, id, stage, s, c), NOT_PROD, Utc::now())
                .await
                .unwrap()
        )
        .2,
        "pass_streak_building"
    );
    let d2 = next_window(&w, id, stage).await;
    send(&w, batch(id, 24, 620, "application")).await;
    let out = closed(
        telemetry::close_window(&w.pool, &d2, NOT_PROD, Utc::now())
            .await
            .unwrap(),
    );
    assert_eq!((out.0.as_str(), out.2), ("block", "paused"));
    assert_eq!(
        get_release(&w.pool, w.scope, id).await.unwrap()["status"],
        "paused"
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
async fn an_unknown_window_never_auto_advances() {
    let w = world(Some("payment.failed")).await;
    let (id, stage, s, c) = active_release(&w, auto_policy()).await;
    let out = closed(
        telemetry::close_window(&w.pool, &due(&w, id, stage, s, c), NOT_PROD, Utc::now())
            .await
            .unwrap(),
    );
    assert_eq!(out.2, "recorded");
    assert_eq!(
        get_release(&w.pool, w.scope, id).await.unwrap()["stages"][1]["status"],
        "pending"
    );
}
#[tokio::test]
async fn due_windows_lists_only_active_stages_past_their_boundary() {
    let w = world(Some("payment.failed")).await;
    let (id, stage, _, _) = active_release(&w, PolicySnapshot::default()).await;
    let list = telemetry::due_windows(&w.pool, Utc::now(), 1000)
        .await
        .unwrap();
    assert!(list
        .iter()
        .any(|d| d.stage_id == stage && d.release_id == id));
    let none = telemetry::due_windows(&w.pool, Utc::now() - Duration::hours(1), 1000)
        .await
        .unwrap();
    assert!(!none.iter().any(|d| d.stage_id == stage));
}

// ----------------------------------------------------------------- ingest and keys

#[tokio::test]
async fn ingest_is_idempotent_validated_attributed_and_never_stores_raw_identity() {
    let w = world(Some("payment.failed")).await;
    let (id, _stage, _, _) = active_release(&w, PolicySnapshot::default()).await;
    let mut good = event(id, 1, "payment.completed", true, 120, "application");
    good.attributes = Some(
        json!({ "currency": "USD", "user_email": "a@b.c", "Phone": "123", "card_last4": "4242" }),
    );
    let r = telemetry::ingest(
        &w.pool,
        w.auth,
        SALT,
        vec![good.clone(), good.clone()],
        Utc::now(),
    )
    .await
    .unwrap();
    assert_eq!(
        (r.accepted, r.duplicates, r.rejected),
        (1, 1, 0),
        "duplicate inside the batch"
    );
    let again = telemetry::ingest(&w.pool, w.auth, SALT, vec![good.clone()], Utc::now())
        .await
        .unwrap();
    assert_eq!(
        (again.accepted, again.duplicates),
        (0, 1),
        "duplicate across batches"
    );

    let row = sqlx::query("SELECT identity_hash, attributes, variant, stage_id, unattributed FROM telemetry_events WHERE event_id = $1").bind(good.event_id).fetch_one(&w.pool).await.unwrap();
    let hash: String = row.get("identity_hash");
    assert_ne!(hash, "user_1");
    assert_eq!(
        hash,
        telemetry::hash_identity(SALT, w.auth.organization_id, "user_1")
    );
    assert_eq!(
        row.get::<serde_json::Value, _>("attributes"),
        json!({ "currency": "USD" }),
        "PII-looking keys are stripped"
    );
    assert_eq!(
        (
            row.get::<String, _>("variant"),
            row.get::<bool, _>("unattributed")
        ),
        ("treatment".to_string(), false)
    );
    assert!(
        row.get::<Option<Uuid>, _>("stage_id").is_some(),
        "attributed to the release's current stage"
    );

    // validation errors are reported per index and nothing is stored for them
    let mut bad_type = event(id, 2, "Payment.Completed", true, 1, "application");
    bad_type.event_type = "Payment.Completed".into();
    let mut bad_latency = event(id, 3, "api.request", true, 700_000, "application");
    bad_latency.latency_ms = Some(700_000);
    let mut stale = event(id, 4, "api.request", true, 5, "application");
    stale.occurred_at = Utc::now() - Duration::minutes(6);
    let r = telemetry::ingest(
        &w.pool,
        w.auth,
        SALT,
        vec![bad_type, bad_latency, stale],
        Utc::now(),
    )
    .await
    .unwrap();
    assert_eq!(r.accepted, 0);
    assert_eq!(
        r.errors,
        vec![
            (0, "telemetry.invalid_schema"),
            (1, "telemetry.invalid_latency"),
            (2, "telemetry.stale_event")
        ]
    );

    // events without a release are accepted but flagged unattributed
    let mut free = event(id, 5, "api.request", true, 5, "application");
    free.release_id = None;
    telemetry::ingest(&w.pool, w.auth, SALT, vec![free.clone()], Utc::now())
        .await
        .unwrap();
    let un: bool = sqlx::query("SELECT unattributed FROM telemetry_events WHERE event_id = $1")
        .bind(free.event_id)
        .fetch_one(&w.pool)
        .await
        .unwrap()
        .get("unattributed");
    assert!(un);
}

#[tokio::test]
async fn a_key_cannot_attribute_events_to_another_projects_release() {
    let a = world(None).await;
    let b = world(None).await;
    let (b_release, _, _, _) = active_release(&b, PolicySnapshot::default()).await;
    let e = event(b_release, 1, "api.request", true, 5, "application");
    let r = telemetry::ingest(&a.pool, a.auth, SALT, vec![e.clone()], Utc::now())
        .await
        .unwrap();
    assert_eq!((r.accepted, r.rejected), (0, 1));
    assert_eq!(r.errors, vec![(0, "telemetry.key_scope")]);
    assert_eq!(
        count(
            &a.pool,
            "SELECT count(*) AS c FROM telemetry_events WHERE release_id = $1",
            b_release
        )
        .await,
        0
    );
}

#[tokio::test]
async fn api_key_authentication_rejects_wrong_malformed_and_revoked_keys() {
    let w = world(None).await;
    let (full, _, _) = telemetry::generate_api_key();
    assert_eq!(
        telemetry::authenticate(&w.pool, &full)
            .await
            .unwrap()
            .unwrap_err(),
        KeyError::Invalid,
        "unknown prefix"
    );
    // valid prefix, wrong secret
    let (_, key) = telemetry::create_api_key(&w.pool, w.scope, &w.owner, w.project_id, "second")
        .await
        .unwrap();
    let prefix = &key["rm_tel_".len().."rm_tel_".len() + 8];
    assert_eq!(
        telemetry::authenticate(&w.pool, &format!("rm_tel_{prefix}_wrong-secret"))
            .await
            .unwrap()
            .unwrap_err(),
        KeyError::Invalid
    );
    for junk in [
        "",
        "Bearer x",
        "rm_tel_",
        "rm_tel_short_x",
        "rm_live_abcdefgh_x",
    ] {
        assert_eq!(
            telemetry::authenticate(&w.pool, junk)
                .await
                .unwrap()
                .unwrap_err(),
            KeyError::Invalid,
            "{junk}"
        );
    }
    assert!(telemetry::authenticate(&w.pool, &key)
        .await
        .unwrap()
        .is_ok());
    // revocation takes effect on the next request
    sqlx::query("UPDATE api_keys SET revoked_at = now() WHERE prefix = $1")
        .bind(prefix)
        .execute(&w.pool)
        .await
        .unwrap();
    assert_eq!(
        telemetry::authenticate(&w.pool, &key)
            .await
            .unwrap()
            .unwrap_err(),
        KeyError::Revoked
    );
    // the stored hash is not the key
    let stored: String = sqlx::query("SELECT key_hash FROM api_keys WHERE prefix = $1")
        .bind(prefix)
        .fetch_one(&w.pool)
        .await
        .unwrap()
        .get("key_hash");
    assert_eq!(stored, telemetry::hash_key(&key));
    assert!(!stored.contains(&key));
}

#[tokio::test]
async fn viewers_cannot_mint_api_keys() {
    let w = world(None).await;
    let viewer = Actor::User {
        id: Uuid::now_v7(),
        role: Role::Viewer,
    };
    assert!(matches!(
        telemetry::create_api_key(&w.pool, w.scope, &viewer, w.project_id, "nope").await,
        Err(persistence::error::RepoError::Forbidden("apikey:manage"))
    ));
}

#[tokio::test]
async fn keys_are_listed_without_secrets_revocation_is_immediate_and_scoped_to_the_tenant() {
    let w = world(None).await;
    let (meta, full) =
        telemetry::create_api_key(&w.pool, w.scope, &w.owner, w.project_id, "ci-pipeline")
            .await
            .unwrap();
    let key_id: Uuid = meta["id"].as_str().unwrap().parse().unwrap();
    let listed = telemetry::list_api_keys(&w.pool, w.scope, &w.owner, w.project_id)
        .await
        .unwrap();
    assert!(listed.len() >= 2, "world() already created one");
    let text = serde_json::to_string(&listed).unwrap();
    assert!(
        !text.contains(&full) && !text.contains("key_hash"),
        "no secret or hash in the list"
    );
    assert!(listed
        .iter()
        .any(|k| k["id"] == meta["id"] && k["revoked_at"].is_null()));

    // works, then revoked: the very next lookup fails (every request re-reads the database)
    assert!(telemetry::authenticate(&w.pool, &full)
        .await
        .unwrap()
        .is_ok());
    assert!(
        telemetry::revoke_api_key(&w.pool, w.scope, &w.owner, w.project_id, key_id)
            .await
            .unwrap()
    );
    assert_eq!(
        telemetry::authenticate(&w.pool, &full)
            .await
            .unwrap()
            .unwrap_err(),
        KeyError::Revoked
    );
    assert!(
        !telemetry::revoke_api_key(&w.pool, w.scope, &w.owner, w.project_id, key_id)
            .await
            .unwrap(),
        "revoking twice is a no-op"
    );
    assert_eq!(count(&w.pool, "SELECT count(*) AS c FROM audit_logs WHERE subject_id = $1 AND action = 'apikey.revoked'", key_id).await, 1);

    // another tenant sees 404, never a 403, and cannot list or revoke
    let other = world(None).await;
    assert!(matches!(
        telemetry::revoke_api_key(&other.pool, other.scope, &other.owner, w.project_id, key_id)
            .await,
        Err(persistence::error::RepoError::NotFound)
    ));
    assert!(matches!(
        telemetry::list_api_keys(&other.pool, other.scope, &other.owner, w.project_id).await,
        Err(persistence::error::RepoError::NotFound)
    ));
    // a key id from another project of the same tenant does not match this project either
    assert!(matches!(
        telemetry::revoke_api_key(&w.pool, w.scope, &w.owner, Uuid::now_v7(), key_id).await,
        Err(persistence::error::RepoError::NotFound)
    ));
    // viewers cannot list or revoke
    let viewer = Actor::User {
        id: Uuid::now_v7(),
        role: Role::Viewer,
    };
    assert!(matches!(
        telemetry::list_api_keys(&w.pool, w.scope, &viewer, w.project_id).await,
        Err(persistence::error::RepoError::Forbidden("apikey:manage"))
    ));
}
