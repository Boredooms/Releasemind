//! Telemetry read APIs, release health, service status and the local synthetic generator, end to end through the router.
use application::coordination::Coordination;
use auth::ClerkVerifier;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::{Duration, Utc};
use control_plane::{router, AppState};
use http_body_util::BodyExt;
use jsonwebtoken::jwk::{Jwk, JwkSet};
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use persistence::telemetry::{close_window, CloseConfig, CloseOutcome, DueWindow};
use serde_json::{json, Value};
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};
use std::sync::Arc;
use tower::ServiceExt;

const ISS: &str = "https://test.clerk.accounts.dev";
const KEY: &[u8] = include_bytes!("../../../crates/auth/tests/fixtures/test_key.pem");
const JWK: &str = include_str!("../../../crates/auth/tests/fixtures/test_key.jwk.json");

struct App {
    router: axum::Router,
    pool: PgPool,
}

async fn app(local: bool, with_redis: bool) -> App {
    let url = std::env::var("TEST_DATABASE_URL")
        .unwrap_or_else(|_| "postgres://releasemind:releasemind@localhost:5432/releasemind".into());
    let pool = PgPoolOptions::new()
        .max_connections(4)
        .connect(&url)
        .await
        .expect("run `docker compose up -d`");
    persistence::MIGRATOR.run(&pool).await.unwrap();
    let redis = if with_redis {
        Some(
            Coordination::connect(
                &std::env::var("TEST_REDIS_URL")
                    .unwrap_or_else(|_| "redis://localhost:6379".into()),
                "test-status",
            )
            .await
            .expect("redis"),
        )
    } else {
        None
    };
    let jwk: Jwk = serde_json::from_str(JWK).unwrap();
    let state = Arc::new(AppState {
        pool: pool.clone(),
        verifier: ClerkVerifier::with_static_jwks(ISS.into(), vec![], JwkSet { keys: vec![jwk] }),
        clerk_secret: None,
        ai: None,
        github: None,
        secrets: integrations::secrets::SecretBox::from_base64(
            "MDEyMzQ1Njc4OWFiY2RlZjAxMjM0NTY3ODlhYmNkZWY=",
            1,
        )
        .unwrap(),
        flagsmith_url: "https://api.flagsmith.com".into(),
        redis,
        local,
        identity_salt: Some("integration-test-salt-0123".into()),
        http: reqwest::Client::new(),
    });
    App {
        router: router(state, &["http://localhost:5173".to_string()]),
        pool,
    }
}

fn token(sub: &str) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let mut h = Header::new(Algorithm::RS256);
    h.kid = Some("kid_test_key".into());
    encode(&h, &json!({ "sub": sub, "iss": ISS, "exp": now + 600, "email": format!("{sub}@payflow.test") }), &EncodingKey::from_rsa_pem(KEY).unwrap()).unwrap()
}

async fn call(
    a: &App,
    method: &str,
    uri: &str,
    tok: &str,
    org: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut r = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", format!("Bearer {tok}"));
    if let Some(o) = org {
        r = r.header("x-organization-id", o);
    }
    let req = match body {
        Some(b) => r
            .header("content-type", "application/json")
            .body(Body::from(b.to_string()))
            .unwrap(),
        None => r.body(Body::empty()).unwrap(),
    };
    let resp = a.router.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    (
        status,
        serde_json::from_slice(&resp.into_body().collect().await.unwrap().to_bytes())
            .unwrap_or(Value::Null),
    )
}

fn uniq() -> String {
    uuid::Uuid::new_v4().simple().to_string()[..10].to_string()
}

struct Rel {
    token: String,
    org: String,
    project: String,
    release: String,
    stage: uuid::Uuid,
    start: chrono::DateTime<Utc>,
    close: chrono::DateTime<Utc>,
}

/// An org with one release whose first stage is active and whose window has just closed (set up directly, as the orchestrator would).
async fn running_release(a: &App) -> Rel {
    let sub = format!("user_tel_{}", uniq());
    let t = token(&sub);
    let (_, org) = call(
        a,
        "POST",
        "/api/v1/organizations",
        &t,
        None,
        Some(json!({ "name": "PayFlow", "slug": format!("payflow-{}", uniq()) })),
    )
    .await;
    let org = org["organization_id"].as_str().unwrap().to_string();
    let (_, p) = call(
        a,
        "POST",
        "/api/v1/projects",
        &t,
        Some(&org),
        Some(json!({ "name": "proj_payflow", "slug": format!("pf-{}", uniq()) })),
    )
    .await;
    let project = p["id"].as_str().unwrap().to_string();
    let (s, _) = call(
        a,
        "PUT",
        &format!("/api/v1/projects/{project}/mapping"),
        &t,
        Some(&org),
        Some(json!({ "business_metric": "payment.failed" })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (_, r) = call(a, "POST", "/api/v1/releases", &t, Some(&org), Some(json!({ "project_id": project, "name": "Payment Engine V2", "environment": "production", "flags": [{ "feature_key": "release_payment_v2", "segment_key": "payment_v2_canary" }] }))).await;
    let release = r["id"].as_str().unwrap().to_string();
    for action in ["analyze"] {
        let (s, _) = call(
            a,
            "POST",
            &format!("/api/v1/releases/{release}/{action}"),
            &t,
            Some(&org),
            None,
        )
        .await;
        assert_eq!(s, StatusCode::ACCEPTED);
    }
    // the orchestrator's part: analysis complete, then start
    let sys = persistence::audit::Actor::System {
        label: "orchestrator",
    };
    let scope = domain::OrganizationScope::new(org.parse().unwrap());
    let rid: uuid::Uuid = release.parse().unwrap();
    persistence::releases::apply_command(
        &a.pool,
        scope,
        rid,
        domain::Command::AnalysisComplete,
        &sys,
        None,
    )
    .await
    .unwrap();
    let (s, _) = call(
        a,
        "POST",
        &format!("/api/v1/releases/{release}/start"),
        &t,
        Some(&org),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED);
    let stage: uuid::Uuid =
        sqlx::query("SELECT id FROM rollout_stages WHERE release_id = $1 AND position = 1")
            .bind(rid)
            .fetch_one(&a.pool)
            .await
            .unwrap()
            .get("id");
    let micros = |t: chrono::DateTime<Utc>| {
        chrono::DateTime::from_timestamp_micros(t.timestamp_micros()).unwrap()
    };
    let (start, close) = (
        micros(Utc::now() - Duration::seconds(290)),
        micros(Utc::now() - Duration::seconds(1)),
    );
    sqlx::query("UPDATE rollout_stages SET status = 'active', window_started_at = $2, window_closes_at = $3 WHERE id = $1").bind(stage).bind(start).bind(close).execute(&a.pool).await.unwrap();
    sqlx::query("UPDATE releases SET current_percentage = 1 WHERE id = $1")
        .bind(rid)
        .execute(&a.pool)
        .await
        .unwrap();
    Rel {
        token: t,
        org,
        project,
        release,
        stage,
        start,
        close,
    }
}

async fn close(a: &App, r: &Rel) -> CloseOutcome {
    let d = DueWindow {
        organization_id: r.org.parse().unwrap(),
        release_id: r.release.parse().unwrap(),
        stage_id: r.stage,
        window_started_at: r.start,
        window_closes_at: r.close,
    };
    close_window(&a.pool, &d, CloseConfig { production: false }, Utc::now())
        .await
        .unwrap()
}

#[tokio::test]
async fn synthetic_healthy_profile_flows_through_ingest_windows_and_the_read_api() {
    let a = app(true, false).await;
    let r = running_release(&a).await;
    let (s, g) = call(
        &a,
        "POST",
        &format!("/api/v1/projects/{}/synthetic-telemetry", r.project),
        &r.token,
        Some(&r.org),
        Some(json!({ "release_id": r.release, "profile": "healthy" })),
    )
    .await;
    assert_eq!(
        (s, g["accepted"].clone(), g["source"].clone()),
        (StatusCode::OK, json!(1000), json!("synthetic")),
        "{g}"
    );
    // deterministic: the same call again is all duplicates
    let (_, again) = call(
        &a,
        "POST",
        &format!("/api/v1/projects/{}/synthetic-telemetry", r.project),
        &r.token,
        Some(&r.org),
        Some(json!({ "release_id": r.release, "profile": "healthy" })),
    )
    .await;
    assert_eq!(
        (again["accepted"].clone(), again["duplicates"].clone()),
        (json!(0), json!(1000))
    );

    assert!(matches!(close(&a, &r).await, CloseOutcome::Closed { .. }));
    let (s, t) = call(
        &a,
        "GET",
        &format!("/api/v1/releases/{}/telemetry", r.release),
        &r.token,
        Some(&r.org),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{t}");
    let w = &t["windows"][0];
    assert_eq!(
        (
            w["count_total"].clone(),
            w["count_success"].clone(),
            w["p95_latency_ms"].clone()
        ),
        (json!(1000), json!(992), json!(280))
    );
    assert!(
        (w["error_rate"].as_f64().unwrap() - 0.8).abs() < 1e-6
            && (w["payment_failure_rate"].as_f64().unwrap() - 0.8).abs() < 1e-6
    );
    assert_eq!(
        (
            w["decision"].clone(),
            w["unknown"].clone(),
            w["source"].clone(),
            w["sufficient"].clone()
        ),
        (json!("pass"), json!(false), json!("synthetic"), json!(true))
    );
    assert_eq!(w["checks"].as_array().unwrap().len(), 4);
    assert_eq!(t["thresholds"]["max_p95_latency_ms"], 500);

    let (_, h) = call(
        &a,
        "GET",
        &format!("/api/v1/releases/{}/health", r.release),
        &r.token,
        Some(&r.org),
        None,
    )
    .await;
    assert_eq!(
        (
            h["health"].clone(),
            h["checks_passed"].clone(),
            h["checks_total"].clone(),
            h["source"].clone()
        ),
        (json!("healthy"), json!(4), json!(4), json!("synthetic"))
    );
}

#[tokio::test]
async fn synthetic_regression_profile_blocks_and_health_is_critical() {
    let a = app(true, false).await;
    let r = running_release(&a).await;
    call(
        &a,
        "POST",
        &format!("/api/v1/projects/{}/synthetic-telemetry", r.project),
        &r.token,
        Some(&r.org),
        Some(json!({ "release_id": r.release, "profile": "regression" })),
    )
    .await;
    assert!(
        matches!(close(&a, &r).await, CloseOutcome::Closed { ref result, .. } if result == "block")
    );
    let (_, t) = call(
        &a,
        "GET",
        &format!("/api/v1/releases/{}/telemetry", r.release),
        &r.token,
        Some(&r.org),
        None,
    )
    .await;
    let w = &t["windows"][0];
    assert!((w["error_rate"].as_f64().unwrap() - 2.4).abs() < 1e-6);
    assert_eq!(
        (w["p95_latency_ms"].clone(), w["decision"].clone()),
        (json!(620), json!("block"))
    );
    let failed: Vec<&str> = w["checks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["passed"] == json!(false))
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        failed,
        ["payment_failure_rate", "error_rate", "p95_latency"]
    );
    let (_, h) = call(
        &a,
        "GET",
        &format!("/api/v1/releases/{}/health", r.release),
        &r.token,
        Some(&r.org),
        None,
    )
    .await;
    assert_eq!(h["health"], "critical");
}

#[tokio::test]
async fn no_evidence_is_unknown_never_healthy_and_gaps_are_visible_with_null_rates() {
    let a = app(true, false).await;
    let r = running_release(&a).await;
    // before any window exists
    let (_, h0) = call(
        &a,
        "GET",
        &format!("/api/v1/releases/{}/health", r.release),
        &r.token,
        Some(&r.org),
        None,
    )
    .await;
    assert_eq!(
        (h0["health"].clone(), h0["reason"].clone()),
        (json!("unknown"), json!("no_decision_yet"))
    );
    close(&a, &r).await; // an empty window
    let (_, t) = call(
        &a,
        "GET",
        &format!("/api/v1/releases/{}/telemetry?range=stage", r.release),
        &r.token,
        Some(&r.org),
        None,
    )
    .await;
    let w = &t["windows"][0];
    assert_eq!(
        (
            w["count_total"].clone(),
            w["unknown"].clone(),
            w["decision"].clone(),
            w["reason"].clone()
        ),
        (
            json!(0),
            json!(true),
            json!("unknown"),
            json!("insufficient_samples")
        )
    );
    assert!(
        w["error_rate"].is_null()
            && w["payment_failure_rate"].is_null()
            && w["p95_latency_ms"].is_null(),
        "no rates, not zeros"
    );
    let (_, h) = call(
        &a,
        "GET",
        &format!("/api/v1/releases/{}/health", r.release),
        &r.token,
        Some(&r.org),
        None,
    )
    .await;
    assert_eq!(h["health"], "unknown");
    // invalid range is a validation error
    let (s, b) = call(
        &a,
        "GET",
        &format!("/api/v1/releases/{}/telemetry?range=forever", r.release),
        &r.token,
        Some(&r.org),
        None,
    )
    .await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (StatusCode::UNPROCESSABLE_ENTITY, Some("validation.failed"))
    );
}

#[tokio::test]
async fn the_generator_is_refused_outside_local_and_other_tenants_get_404() {
    let deployed = app(false, false).await;
    let r = running_release(&deployed).await;
    let (s, b) = call(
        &deployed,
        "POST",
        &format!("/api/v1/projects/{}/synthetic-telemetry", r.project),
        &r.token,
        Some(&r.org),
        Some(json!({ "release_id": r.release, "profile": "healthy" })),
    )
    .await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (StatusCode::FORBIDDEN, Some("feature.disabled"))
    );
    let n: i64 =
        sqlx::query("SELECT count(*) AS c FROM telemetry_events WHERE release_id = $1::uuid")
            .bind(&r.release)
            .fetch_one(&deployed.pool)
            .await
            .unwrap()
            .get("c");
    assert_eq!(n, 0);

    // another tenant: telemetry and health are 404, and so is generating for a foreign release
    let local = app(true, false).await;
    let other = running_release(&local).await;
    for path in [
        format!("/api/v1/releases/{}/telemetry", r.release),
        format!("/api/v1/releases/{}/health", r.release),
    ] {
        let (s, b) = call(&local, "GET", &path, &other.token, Some(&other.org), None).await;
        assert_eq!(
            (s, b["error"]["code"].as_str()),
            (StatusCode::NOT_FOUND, Some("resource.not_found")),
            "{path}"
        );
    }
    let (s, _) = call(
        &local,
        "POST",
        &format!("/api/v1/projects/{}/synthetic-telemetry", other.project),
        &other.token,
        Some(&other.org),
        Some(json!({ "release_id": r.release, "profile": "healthy" })),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, b) = call(
        &local,
        "POST",
        &format!("/api/v1/projects/{}/synthetic-telemetry", other.project),
        &other.token,
        Some(&other.org),
        Some(json!({ "release_id": other.release, "profile": "chaos" })),
    )
    .await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (StatusCode::UNPROCESSABLE_ENTITY, Some("validation.failed"))
    );
}

#[tokio::test]
async fn system_status_reports_database_redis_and_outbox_lag() {
    let a = app(true, true).await;
    let t = token(&format!("user_status_{}", uniq()));
    let (s, b) = call(&a, "GET", "/api/v1/system-status", &t, None, None).await;
    assert_eq!(s, StatusCode::OK, "{b}");
    assert_eq!(
        (b["database"].clone(), b["redis"].clone()),
        (json!("ok"), json!("ok"))
    );
    assert!(b["outbox"]["pending"].is_i64() && b["outbox"]["dead_letters"].is_i64());
    assert!(matches!(b["status"].as_str(), Some("ok" | "degraded")));
    let no_redis = app(true, false).await;
    let (_, c) = call(&no_redis, "GET", "/api/v1/system-status", &t, None, None).await;
    assert_eq!(c["redis"], "not_configured");
    let anon = Request::builder()
        .method("GET")
        .uri("/api/v1/system-status")
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        a.router.clone().oneshot(anon).await.unwrap().status(),
        StatusCode::UNAUTHORIZED
    );
}
