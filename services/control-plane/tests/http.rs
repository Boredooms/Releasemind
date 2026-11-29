//! HTTP-level tests: real router, real Postgres, JWTs signed by a throwaway test key whose public
//! half is served as the verifier's static JWKS.
use auth::ClerkVerifier;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use control_plane::{router, AppState};
use http_body_util::BodyExt;
use jsonwebtoken::jwk::{Jwk, JwkSet};
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use serde_json::{json, Value};
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use tower::ServiceExt;

const ISS: &str = "https://test.clerk.accounts.dev";
const KEY: &[u8] = include_bytes!("../../../crates/auth/tests/fixtures/test_key.pem");
const JWK: &str = include_str!("../../../crates/auth/tests/fixtures/test_key.jwk.json");

async fn app() -> axum::Router {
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
    let state = Arc::new(AppState {
        pool,
        verifier,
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
    router(state, &["http://localhost:5173".to_string()])
}

fn token(sub: &str, email: &str) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let mut h = Header::new(Algorithm::RS256);
    h.kid = Some("kid_test_key".into());
    encode(
        &h,
        &json!({ "sub": sub, "iss": ISS, "exp": now + 600, "email": email }),
        &EncodingKey::from_rsa_pem(KEY).unwrap(),
    )
    .unwrap()
}

async fn call(
    app: &axum::Router,
    method: &str,
    uri: &str,
    tok: Option<&str>,
    org: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut r = Request::builder().method(method).uri(uri);
    if let Some(t) = tok {
        r = r.header("authorization", format!("Bearer {t}"));
    }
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

#[tokio::test]
async fn unauthenticated_and_malformed_requests_are_401_with_catalogue_codes() {
    let app = app().await;
    let (s, b) = call(&app, "GET", "/api/v1/me", None, None, None).await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (StatusCode::UNAUTHORIZED, Some("auth.missing_token"))
    );
    let (s, b) = call(&app, "GET", "/api/v1/me", Some("not.a.jwt"), None, None).await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (StatusCode::UNAUTHORIZED, Some("auth.invalid_token"))
    );
}

#[tokio::test]
async fn end_to_end_release_flow_and_cross_tenant_404() {
    let app = app().await;
    let sub_a = format!("user_a_{}", uniq());
    let sub_b = format!("user_b_{}", uniq());
    let ta = token(&sub_a, "maya@payflow.test");
    let tb = token(&sub_b, "eve@other.test");

    // first sign-in provisions the user once; no organisations yet
    let (s, me) = call(&app, "GET", "/api/v1/me", Some(&ta), None, None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(me["user"]["email"], "m***@payflow.test");
    assert_eq!(me["organizations"].as_array().unwrap().len(), 0);

    // tenant routes need an organisation
    let (s, b) = call(&app, "GET", "/api/v1/projects", Some(&ta), None, None).await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (StatusCode::FORBIDDEN, Some("org.not_member"))
    );

    let (s, org) = call(
        &app,
        "POST",
        "/api/v1/organizations",
        Some(&ta),
        None,
        Some(json!({ "name": "PayFlow", "slug": format!("payflow-{}", uniq()) })),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{org}");
    let org_id = org["organization_id"].as_str().unwrap().to_string();

    let (s, me) = call(&app, "GET", "/api/v1/me", Some(&ta), None, None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(me["active_organization_id"], org_id);
    assert!(me["organizations"][0]["permissions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|p| p == "org:delete"));

    let (s, p) = call(
        &app,
        "POST",
        "/api/v1/projects",
        Some(&ta),
        None,
        Some(json!({ "name": "proj_payflow", "slug": format!("pf-{}", uniq()) })),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{p}");
    let project_id = p["id"].as_str().unwrap();

    let (s, rel) = call(
        &app, "POST", "/api/v1/releases", Some(&ta), None,
        Some(json!({ "project_id": project_id, "name": "Payment Engine V2", "environment": "production",
                     "flags": [{ "feature_key": "release_payment_v2", "segment_key": "payment_v2_canary" }] })),
    ).await;
    assert_eq!(s, StatusCode::CREATED, "{rel}");
    let rid = rel["id"].as_str().unwrap().to_string();
    assert_eq!(rel["status"], "draft");
    assert_eq!(rel["policy_snapshot"]["max_p95_latency_ms"], 500);

    // invalid ladder => 422 release.invalid_stages
    let (s, b) = call(
        &app, "POST", "/api/v1/releases", Some(&ta), None,
        Some(json!({ "project_id": project_id, "name": "Bad Ladder", "environment": "production", "stages": [{"percentage": 5}, {"percentage": 1}] })),
    ).await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            Some("release.invalid_stages")
        )
    );

    // illegal transition: start while draft
    let (s, b) = call(
        &app,
        "POST",
        &format!("/api/v1/releases/{rid}/start"),
        Some(&ta),
        None,
        None,
    )
    .await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (StatusCode::CONFLICT, Some("release.invalid_transition"))
    );

    let (s, b) = call(
        &app,
        "POST",
        &format!("/api/v1/releases/{rid}/analyze"),
        Some(&ta),
        None,
        None,
    )
    .await;
    assert_eq!(s, StatusCode::ACCEPTED, "{b}");
    assert_eq!(b["release"]["status"], "analyzing");

    // another user cannot see it: naming the org they are not in => 404; their own org => 404
    let (s, b) = call(
        &app,
        "GET",
        &format!("/api/v1/releases/{rid}"),
        Some(&tb),
        Some(&org_id),
        None,
    )
    .await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (StatusCode::NOT_FOUND, Some("resource.not_found"))
    );
    let (s, org_b) = call(
        &app,
        "POST",
        "/api/v1/organizations",
        Some(&tb),
        None,
        Some(json!({ "name": "Other Co", "slug": format!("other-{}", uniq()) })),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let org_b_id = org_b["organization_id"].as_str().unwrap();
    let (s, b) = call(
        &app,
        "GET",
        &format!("/api/v1/releases/{rid}"),
        Some(&tb),
        Some(org_b_id),
        None,
    )
    .await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (StatusCode::NOT_FOUND, Some("resource.not_found"))
    );
    let (s, b) = call(
        &app,
        "POST",
        &format!("/api/v1/releases/{rid}/pause"),
        Some(&tb),
        Some(org_b_id),
        Some(json!({"reason": "cross tenant attempt"})),
    )
    .await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (StatusCode::NOT_FOUND, Some("resource.not_found"))
    );

    // timeline shows the audit rows written by the transitions
    let (s, tl) = call(
        &app,
        "GET",
        &format!("/api/v1/releases/{rid}/timeline"),
        Some(&ta),
        None,
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let actions: Vec<&str> = tl["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["action"].as_str().unwrap())
        .collect();
    assert_eq!(actions, ["release.created", "release.analyzed"]);

    let (s, d) = call(&app, "GET", "/api/v1/dashboard", Some(&ta), None, None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(d["pending_approvals"], 0);
}

#[tokio::test]
async fn cors_preflight_rejects_unlisted_origin() {
    let app = app().await;
    let req = |origin: &str| {
        Request::builder()
            .method("OPTIONS")
            .uri("/api/v1/me")
            .header("origin", origin)
            .header("access-control-request-method", "GET")
            .body(Body::empty())
            .unwrap()
    };
    let ok = app
        .clone()
        .oneshot(req("http://localhost:5173"))
        .await
        .unwrap();
    assert_eq!(
        ok.headers().get("access-control-allow-origin").unwrap(),
        "http://localhost:5173"
    );
    let bad = app
        .clone()
        .oneshot(req("https://evil.example"))
        .await
        .unwrap();
    assert!(bad.headers().get("access-control-allow-origin").is_none());
}
