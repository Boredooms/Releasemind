//! Organisation settings through the real router: the self-approval switch the approval rule depends on.
use auth::ClerkVerifier;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use control_plane::{router, AppState};
use http_body_util::BodyExt;
use jsonwebtoken::jwk::{Jwk, JwkSet};
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use serde_json::{json, Value};
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::sync::Arc;
use tower::ServiceExt;

const ISS: &str = "https://test.clerk.accounts.dev";
const KEY: &[u8] = include_bytes!("../../../crates/auth/tests/fixtures/test_key.pem");
const JWK: &str = include_str!("../../../crates/auth/tests/fixtures/test_key.jwk.json");

struct App {
    router: axum::Router,
    #[allow(dead_code)]
    pool: PgPool,
}

async fn app() -> App {
    let url = std::env::var("TEST_DATABASE_URL")
        .unwrap_or_else(|_| "postgres://releasemind:releasemind@localhost:5432/releasemind".into());
    let pool = PgPoolOptions::new()
        .max_connections(4)
        .connect(&url)
        .await
        .expect("run `docker compose up -d`");
    persistence::MIGRATOR.run(&pool).await.unwrap();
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
        redis: None,
        local: true,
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

async fn seed(a: &App) -> (String, String, String, String) {
    let sub = format!("user_org_{}", uniq());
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
    let org_id = org["organization_id"].as_str().unwrap().to_string();
    let (_, p) = call(
        a,
        "POST",
        "/api/v1/projects",
        &t,
        Some(&org_id),
        Some(json!({ "name": "proj_payflow", "slug": format!("pf-{}", uniq()) })),
    )
    .await;
    (sub, t, org_id, p["id"].as_str().unwrap().to_string())
}

#[tokio::test]
async fn owner_reads_and_toggles_self_approval_and_it_is_audited() {
    let a = app().await;
    let (_, t, org, _) = seed(&a).await;
    let uri = format!("/api/v1/organizations/{org}");
    let (s, b) = call(&a, "GET", &uri, &t, Some(&org), None).await;
    assert_eq!(s, StatusCode::OK, "{b}");
    assert_eq!(
        b["settings"]["allow_self_approval"], false,
        "default is off"
    );
    let (s, b) = call(
        &a,
        "PATCH",
        &uri,
        &t,
        Some(&org),
        Some(json!({ "settings": { "allow_self_approval": true } })),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{b}");
    assert_eq!(b["settings"]["allow_self_approval"], true);
    let (_, b) = call(
        &a,
        "PATCH",
        &uri,
        &t,
        Some(&org),
        Some(json!({ "name": "PayFlow Ltd" })),
    )
    .await;
    assert_eq!(
        (
            b["name"].as_str(),
            b["settings"]["allow_self_approval"].as_bool()
        ),
        (Some("PayFlow Ltd"), Some(true)),
        "name change keeps the setting"
    );
    let (_, audit) = call(&a, "GET", "/api/v1/audit-logs", &t, Some(&org), None).await;
    assert!(
        audit["items"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["action"] == "organization.updated")
            .count()
            >= 2
    );
}
#[tokio::test]
async fn another_tenant_cannot_read_or_change_an_organisation() {
    let a = app().await;
    let (_, _, org1, _) = seed(&a).await;
    let (_, t2, org2, _) = seed(&a).await;
    let uri = format!("/api/v1/organizations/{org1}");
    let (s, _) = call(&a, "GET", &uri, &t2, Some(&org2), None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = call(
        &a,
        "PATCH",
        &uri,
        &t2,
        Some(&org2),
        Some(json!({ "settings": { "allow_self_approval": true } })),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}
#[tokio::test]
async fn invalid_name_and_unknown_fields_are_rejected() {
    let a = app().await;
    let (_, t, org, _) = seed(&a).await;
    let uri = format!("/api/v1/organizations/{org}");
    let (s, _) = call(
        &a,
        "PATCH",
        &uri,
        &t,
        Some(&org),
        Some(json!({ "name": "x" })),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, _) = call(
        &a,
        "PATCH",
        &uri,
        &t,
        Some(&org),
        Some(json!({ "settings": { "plan": "enterprise" } })),
    )
    .await;
    assert!(s.is_client_error(), "unknown setting refused, got {s}");
}
