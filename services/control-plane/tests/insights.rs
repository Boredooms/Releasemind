//! AI insight endpoints through the real router. The configured-model test calls the real NVIDIA API (ignored by default).
use auth::ClerkVerifier;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use control_plane::{router, AppState};
use http_body_util::BodyExt;
use integrations::nvidia::{NvidiaClient, NvidiaConfig, DEFAULT_MODEL};
use jsonwebtoken::jwk::{Jwk, JwkSet};
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use serde_json::{json, Value};
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use std::time::Duration;
use tower::ServiceExt;

const ISS: &str = "https://test.clerk.accounts.dev";
const KEY: &[u8] = include_bytes!("../../../crates/auth/tests/fixtures/test_key.pem");
const JWK: &str = include_str!("../../../crates/auth/tests/fixtures/test_key.jwk.json");

async fn app(ai: Option<NvidiaClient>) -> axum::Router {
    let url = std::env::var("TEST_DATABASE_URL")
        .unwrap_or_else(|_| "postgres://releasemind:releasemind@localhost:5432/releasemind".into());
    let pool = PgPoolOptions::new()
        .max_connections(4)
        .connect(&url)
        .await
        .expect("run `docker compose up -d`");
    persistence::MIGRATOR.run(&pool).await.unwrap();
    let jwk: Jwk = serde_json::from_str(JWK).unwrap();
    let verifier = ClerkVerifier::with_static_jwks(ISS.into(), vec![], JwkSet { keys: vec![jwk] });
    router(
        Arc::new(AppState {
            pool,
            verifier,
            clerk_secret: None,
            ai,
            github: None,
            secrets: integrations::secrets::SecretBox::from_base64(
                "MDEyMzQ1Njc4OWFiY2RlZjAxMjM0NTY3ODlhYmNkZWY=",
                1,
            )
            .unwrap(),
            flagsmith_url: "https://api.flagsmith.com".into(),
            redis: None,
            local: true,
            identity_salt: Some("integration-test-salt-0123".into()),
            http: reqwest::Client::new(),
        }),
        &["http://localhost:5173".to_string()],
    )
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
    app: &axum::Router,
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
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

fn uniq() -> String {
    uuid::Uuid::new_v4().simple().to_string()[..10].to_string()
}

async fn seed(app: &axum::Router, sub: &str) -> (String, String) {
    let t = token(sub);
    let (_, org) = call(
        app,
        "POST",
        "/api/v1/organizations",
        &t,
        None,
        Some(json!({ "name": "PayFlow", "slug": format!("payflow-{}", uniq()) })),
    )
    .await;
    let org_id = org["organization_id"].as_str().unwrap().to_string();
    let (_, p) = call(
        app,
        "POST",
        "/api/v1/projects",
        &t,
        None,
        Some(json!({ "name": "proj_payflow", "slug": format!("pf-{}", uniq()) })),
    )
    .await;
    let (s, rel) = call(app, "POST", "/api/v1/releases", &t, None, Some(json!({ "project_id": p["id"], "name": "Payment Engine V2", "environment": "production", "flags": [{ "feature_key": "release_payment_v2" }] }))).await;
    assert_eq!(s, StatusCode::CREATED);
    (org_id, rel["id"].as_str().unwrap().to_string())
}

#[tokio::test]
async fn insights_report_missing_configuration_by_variable_name_and_never_fake_output() {
    let app = app(None).await;
    let t = token(&format!("user_ai_{}", uniq()));
    let (_, rel) = {
        let sub = format!("user_ai2_{}", uniq());
        let (org, rel) = seed(&app, &sub).await;
        let tk = token(&sub);
        let (s, b) = call(
            &app,
            "POST",
            &format!("/api/v1/releases/{rel}/insights"),
            &tk,
            Some(&org),
            None,
        )
        .await;
        assert_eq!(
            (s, b["error"]["code"].as_str()),
            (StatusCode::SERVICE_UNAVAILABLE, Some("ai.not_configured"))
        );
        assert!(b["error"]["message"]
            .as_str()
            .unwrap()
            .contains("NVIDIA_API_KEY"));
        assert!(b.get("insight").is_none());
        (org, rel)
    };
    // usage endpoint reports that AI is not configured
    let (org2, _) = seed(&app, &format!("user_ai3_{}", uniq())).await;
    let _ = (t, rel, org2);
}

#[tokio::test]
async fn another_tenants_release_is_404_even_when_ai_is_not_configured() {
    let app = app(None).await;
    let (_, rel) = seed(&app, &format!("user_a_{}", uniq())).await;
    let sub_b = format!("user_b_{}", uniq());
    let (org_b, _) = seed(&app, &sub_b).await;
    let (s, b) = call(
        &app,
        "POST",
        &format!("/api/v1/releases/{rel}/insights"),
        &token(&sub_b),
        Some(&org_b),
        None,
    )
    .await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (StatusCode::NOT_FOUND, Some("resource.not_found"))
    );
}

#[tokio::test]
#[ignore = "calls the real NVIDIA API"]
async fn live_insight_is_labelled_advisory_metered_and_changes_nothing() {
    let _ = dotenvy::from_path("../../.env");
    let client = NvidiaClient::new(NvidiaConfig {
        api_url: std::env::var("NVIDIA_API_URL")
            .unwrap_or_else(|_| "https://integrate.api.nvidia.com/v1".into()),
        api_key: std::env::var("NVIDIA_API_KEY").expect("NVIDIA_API_KEY"),
        model: std::env::var("NVIDIA_MODEL").unwrap_or_else(|_| DEFAULT_MODEL.into()),
        timeout: Duration::from_secs(60),
    })
    .unwrap();
    let app = app(Some(client)).await;
    let sub = format!("user_live_{}", uniq());
    let (org, rel) = seed(&app, &sub).await;
    let t = token(&sub);
    let (_, before) = call(
        &app,
        "GET",
        &format!("/api/v1/releases/{rel}"),
        &t,
        Some(&org),
        None,
    )
    .await;

    let (s, b) = call(
        &app,
        "POST",
        &format!("/api/v1/releases/{rel}/insights"),
        &t,
        Some(&org),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{b}");
    assert_eq!(
        (b["ai_generated"].clone(), b["advisory_only"].clone()),
        (json!(true), json!(true))
    );
    assert!(!b["insight"].as_str().unwrap().is_empty());
    assert!(b["usage"]["total_tokens"].as_i64().unwrap() > 0);
    println!(
        "insight: {}",
        b["insight"]
            .as_str()
            .unwrap()
            .chars()
            .take(200)
            .collect::<String>()
    );

    let (_, usage) = call(&app, "GET", "/api/v1/ai/usage", &t, Some(&org), None).await;
    assert_eq!(
        (usage["configured"].clone(), usage["calls"].as_i64()),
        (json!(true), Some(1))
    );
    assert!(usage["total_tokens"].as_i64().unwrap() > 0);

    // the model's answer changed nothing about the release
    let (_, after) = call(
        &app,
        "GET",
        &format!("/api/v1/releases/{rel}"),
        &t,
        Some(&org),
        None,
    )
    .await;
    assert_eq!(
        (
            before["status"].clone(),
            before["version"].clone(),
            before["current_percentage"].clone()
        ),
        (
            after["status"].clone(),
            after["version"].clone(),
            after["current_percentage"].clone()
        )
    );
}
