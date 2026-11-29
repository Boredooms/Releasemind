//! HTTP-level ingest tests: real router, PostgreSQL and Redis (docker compose by default).
use application::coordination::Coordination;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::{Duration, Utc};
use domain::{Command, OrganizationScope, Role};
use http_body_util::BodyExt;
use persistence::audit::Actor;
use persistence::releases::{apply_command, create_release, NewRelease};
use persistence::{identity, projects, telemetry};
use serde_json::{json, Value};
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};
use std::sync::Arc;
use telemetry_engine::{closer_tick, router, AppState};
use tower::ServiceExt;
use uuid::Uuid;

fn tag() -> String {
    Uuid::new_v4().simple().to_string()[..10].to_string()
}

struct Ctx {
    pool: PgPool,
    app: axum::Router,
    scope: OrganizationScope,
    owner: Actor,
    project_id: Uuid,
    key: String,
    coordination: Coordination,
}

async fn ctx(limit: u32) -> Ctx {
    let url = std::env::var("TEST_DATABASE_URL")
        .unwrap_or_else(|_| "postgres://releasemind:releasemind@localhost:5432/releasemind".into());
    let pool = PgPoolOptions::new()
        .max_connections(4)
        .connect(&url)
        .await
        .expect("run `docker compose up -d`");
    persistence::MIGRATOR.run(&pool).await.unwrap();
    let redis = std::env::var("TEST_REDIS_URL").unwrap_or_else(|_| "redis://localhost:6379".into());
    let coordination = Coordination::connect(&redis, &format!("test-{}", tag()))
        .await
        .unwrap();
    let uid = identity::upsert_user(
        &pool,
        &format!("user_{}", tag()),
        "owner@example.test",
        None,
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
    let (_, key) = telemetry::create_api_key(&pool, scope, &owner, project_id, "ci")
        .await
        .unwrap();
    let state = Arc::new(AppState {
        pool: pool.clone(),
        limiter: Arc::new(coordination.clone()),
        identity_salt: "integration-test-salt".into(),
        rate_limit_per_min: limit,
        max_batch_events: 500,
    });
    Ctx {
        pool,
        app: router(state),
        scope,
        owner,
        project_id,
        key,
        coordination,
    }
}

async fn call(
    c: &Ctx,
    path: &str,
    key: Option<&str>,
    body: Value,
) -> (StatusCode, Value, Option<String>) {
    let mut r = Request::builder()
        .method("POST")
        .uri(path)
        .header("content-type", "application/json");
    if let Some(k) = key {
        r = r.header("authorization", format!("Bearer {k}"));
    }
    let resp = c
        .app
        .clone()
        .oneshot(r.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let status = resp.status();
    let retry = resp
        .headers()
        .get("retry-after")
        .map(|v| v.to_str().unwrap().to_string());
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        retry,
    )
}

fn ev() -> Value {
    json!({ "event_id": Uuid::now_v7(), "event_type": "payment.completed", "success": true, "latency_ms": 120, "occurred_at": Utc::now(), "identity_id": "user_1", "unknown_future_field": 1 })
}

#[tokio::test]
async fn keys_are_required_and_failures_use_catalogue_codes() {
    let c = ctx(600).await;
    let (s, b, _) = call(&c, "/api/v1/telemetry/events", None, ev()).await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (StatusCode::UNAUTHORIZED, Some("telemetry.invalid_key"))
    );
    let (s, b, _) = call(
        &c,
        "/api/v1/telemetry/events",
        Some("rm_tel_deadbeef_nope"),
        ev(),
    )
    .await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (StatusCode::UNAUTHORIZED, Some("telemetry.invalid_key"))
    );
    let prefix = &c.key[7..15];
    sqlx::query("UPDATE api_keys SET revoked_at = now() WHERE prefix = $1")
        .bind(prefix)
        .execute(&c.pool)
        .await
        .unwrap();
    let (s, b, _) = call(&c, "/api/v1/telemetry/events", Some(&c.key), ev()).await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (StatusCode::UNAUTHORIZED, Some("telemetry.key_revoked"))
    );
}

#[tokio::test]
async fn a_valid_event_is_accepted_once_and_a_replay_is_counted_as_a_duplicate() {
    let c = ctx(600).await;
    let e = ev();
    let (s, b, _) = call(&c, "/api/v1/telemetry/events", Some(&c.key), e.clone()).await;
    assert_eq!(
        (s, b["accepted"].as_i64(), b["duplicates"].as_i64()),
        (StatusCode::ACCEPTED, Some(1), Some(0))
    );
    let (_, b, _) = call(&c, "/api/v1/telemetry/events", Some(&c.key), e.clone()).await;
    assert_eq!(
        (b["accepted"].as_i64(), b["duplicates"].as_i64()),
        (Some(0), Some(1))
    );
    let n: i64 =
        sqlx::query("SELECT count(*) AS c FROM telemetry_events WHERE event_id = $1::uuid")
            .bind(e["event_id"].as_str().unwrap())
            .fetch_one(&c.pool)
            .await
            .unwrap()
            .get("c");
    assert_eq!(n, 1);
    // missing the mandatory `success` field
    let mut bad = ev();
    bad.as_object_mut().unwrap().remove("success");
    let (s, b, _) = call(&c, "/api/v1/telemetry/events", Some(&c.key), bad).await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            Some("telemetry.invalid_schema")
        )
    );
}

#[tokio::test]
async fn batches_report_per_index_errors_and_refuse_when_most_events_are_invalid() {
    let c = ctx(600).await;
    let mut stale = ev();
    stale["occurred_at"] = json!(Utc::now() - Duration::minutes(10));
    let (s, b, _) = call(
        &c,
        "/api/v1/telemetry/batches",
        Some(&c.key),
        json!({ "events": [ev(), stale, ev()] }),
    )
    .await;
    assert_eq!(
        (s, b["accepted"].as_i64(), b["rejected"].as_i64()),
        (StatusCode::ACCEPTED, Some(2), Some(1))
    );
    assert_eq!(
        b["errors"][0],
        json!({ "index": 1, "code": "telemetry.stale_event" })
    );

    let before: i64 =
        sqlx::query("SELECT count(*) AS c FROM telemetry_events WHERE organization_id = $1")
            .bind(c.scope.id())
            .fetch_one(&c.pool)
            .await
            .unwrap()
            .get("c");
    let (s, b, _) = call(
        &c,
        "/api/v1/telemetry/batches",
        Some(&c.key),
        json!({ "events": [ev(), { "nonsense": true }, { "also": "bad" }] }),
    )
    .await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            Some("telemetry.invalid_schema")
        )
    );
    let after: i64 =
        sqlx::query("SELECT count(*) AS c FROM telemetry_events WHERE organization_id = $1")
            .bind(c.scope.id())
            .fetch_one(&c.pool)
            .await
            .unwrap()
            .get("c");
    assert_eq!(
        before, after,
        "nothing is accepted when more than half the batch is invalid"
    );

    let (s, _, _) = call(
        &c,
        "/api/v1/telemetry/batches",
        Some(&c.key),
        json!({ "events": [] }),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn the_per_key_rate_limit_returns_429_with_retry_after() {
    let c = ctx(3).await;
    for _ in 0..3 {
        assert_eq!(
            call(&c, "/api/v1/telemetry/events", Some(&c.key), ev())
                .await
                .0,
            StatusCode::ACCEPTED
        );
    }
    let (s, b, retry) = call(&c, "/api/v1/telemetry/events", Some(&c.key), ev()).await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (StatusCode::TOO_MANY_REQUESTS, Some("rate_limited"))
    );
    assert!(retry.unwrap().parse::<u64>().unwrap() >= 1);
}

#[tokio::test]
async fn ingest_to_decision_end_to_end_through_the_http_api_and_the_closer() {
    let c = ctx(600).await;
    sqlx::query("UPDATE projects SET settings = jsonb_build_object('business_metric','payment.failed') WHERE id = $1").bind(c.project_id).execute(&c.pool).await.unwrap();
    let mut n = NewRelease::with_defaults(c.project_id, "Payment Engine V2", "production");
    n.flags = vec![(
        "release_payment_v2".into(),
        Some("payment_v2_canary".into()),
    )];
    let rel = create_release(&c.pool, c.scope, &c.owner, n).await.unwrap();
    let id: Uuid = rel["id"].as_str().unwrap().parse().unwrap();
    let sys = Actor::System {
        label: "orchestrator",
    };
    apply_command(&c.pool, c.scope, id, Command::Analyze, &c.owner, None)
        .await
        .unwrap();
    apply_command(&c.pool, c.scope, id, Command::AnalysisComplete, &sys, None)
        .await
        .unwrap();
    apply_command(&c.pool, c.scope, id, Command::Start, &c.owner, None)
        .await
        .unwrap();
    let stage: Uuid =
        sqlx::query("SELECT id FROM rollout_stages WHERE release_id = $1 AND position = 1")
            .bind(id)
            .fetch_one(&c.pool)
            .await
            .unwrap()
            .get("id");
    let start = Utc::now() - Duration::seconds(290);
    let close = Utc::now() - Duration::seconds(1);
    sqlx::query("UPDATE rollout_stages SET status = 'active', window_started_at = $2, window_closes_at = $3 WHERE id = $1").bind(stage).bind(start).bind(close).execute(&c.pool).await.unwrap();
    sqlx::query("UPDATE releases SET current_percentage = 1 WHERE id = $1")
        .bind(id)
        .execute(&c.pool)
        .await
        .unwrap();

    // 1 000 healthy events through the real HTTP API, in two batches of 500.
    for half in 0..2 {
        let events: Vec<Value> = (0..500)
            .map(|j| {
                let i = half * 500 + j;
                let failed = i < 8;
                json!({ "event_id": Uuid::now_v7(), "event_type": if failed { "payment.failed" } else { "payment.completed" }, "release_id": id,
                        "success": !failed, "latency_ms": if i < 950 { 280 } else { 300 + i }, "occurred_at": Utc::now() - Duration::seconds(100),
                        "identity_id": format!("u{i}"), "source": "application" })
            })
            .collect();
        let (s, b, _) = call(
            &c,
            "/api/v1/telemetry/batches",
            Some(&c.key),
            json!({ "events": events }),
        )
        .await;
        assert_eq!(
            (s, b["accepted"].as_i64()),
            (StatusCode::ACCEPTED, Some(500)),
            "{b}"
        );
    }
    // The shared test database also holds due windows from other suites, and one tick closes at most
    // 100 in due order, so keep ticking until this release's window has been closed.
    let mut closed_total = 0;
    for _ in 0..200 {
        closed_total += closer_tick(&c.pool, &c.coordination, "test-owner", false)
            .await
            .unwrap();
        let done: i64 =
            sqlx::query("SELECT count(*) AS c FROM release_decisions WHERE release_id = $1")
                .bind(id)
                .fetch_one(&c.pool)
                .await
                .unwrap()
                .get("c");
        if done > 0 {
            break;
        }
    }
    assert!(closed_total >= 1);
    let d = sqlx::query("SELECT result, sample_count FROM release_decisions WHERE release_id = $1")
        .bind(id)
        .fetch_one(&c.pool)
        .await
        .unwrap();
    assert_eq!(
        (
            d.get::<String, _>("result"),
            d.get::<i32, _>("sample_count")
        ),
        ("pass".to_string(), 1000)
    );
    let status: String = sqlx::query("SELECT status FROM releases WHERE id = $1")
        .bind(id)
        .fetch_one(&c.pool)
        .await
        .unwrap()
        .get("status");
    assert_eq!(status, "awaiting_approval");
}

#[tokio::test]
async fn only_one_closer_runs_at_a_time() {
    let c = ctx(600).await;
    assert!(c
        .coordination
        .try_lock("telemetry-closer", "other-replica", 5_000)
        .await
        .unwrap());
    assert_eq!(
        closer_tick(&c.pool, &c.coordination, "me", false)
            .await
            .unwrap(),
        0,
        "a replica that does not hold the lock does nothing"
    );
}

/// A limiter that always errors, standing in for an unreachable Redis (test-only).
struct Down;

#[async_trait::async_trait]
impl telemetry_engine::RateLimiter for Down {
    async fn check(
        &self,
        _key: &str,
        _limit: u32,
        _window: u64,
    ) -> Result<application::coordination::RateDecision, application::coordination::CoordinationError>
    {
        Err(application::coordination::CoordinationError::Unavailable)
    }
}

#[tokio::test]
async fn ingest_fails_closed_with_503_when_the_rate_limiter_is_unavailable() {
    let c = ctx(600).await;
    let state = Arc::new(AppState {
        pool: c.pool.clone(),
        limiter: Arc::new(Down),
        identity_salt: "integration-test-salt".into(),
        rate_limit_per_min: 600,
        max_batch_events: 500,
    });
    let app = router(state);
    let e = ev();
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/telemetry/events")
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {}", c.key))
        .body(Body::from(e.to_string()))
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body: Value =
        serde_json::from_slice(&resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(body["error"]["code"], "rate_limiter.unavailable");
    assert_eq!(body["error"]["retryable"], true);
    let stored: i64 =
        sqlx::query("SELECT count(*) AS c FROM telemetry_events WHERE event_id = $1::uuid")
            .bind(e["event_id"].as_str().unwrap())
            .fetch_one(&c.pool)
            .await
            .unwrap()
            .get("c");
    assert_eq!(
        stored, 0,
        "nothing is accepted while the limit cannot be enforced"
    );
}
