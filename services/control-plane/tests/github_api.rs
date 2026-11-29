//! GitHub connection endpoints through the real router, with the GitHub App deliberately not configured.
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
    let sub = format!("user_gh_{}", uniq());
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
async fn status_says_which_variables_are_missing_when_github_is_not_configured() {
    let a = app().await;
    let (_, t, org, project) = seed(&a).await;
    let (s, b) = call(
        &a,
        "GET",
        &format!("/api/v1/integrations/github/status?project_id={project}"),
        &t,
        Some(&org),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(b["configured"], false);
    assert_eq!(b["installed"], false);
    assert_eq!(b["missing"], json!(["GITHUB_APP_ID", "GITHUB_PRIVATE_KEY"]));
}
#[tokio::test]
async fn repository_is_set_validated_and_cleared_from_the_api() {
    let a = app().await;
    let (_, t, org, project) = seed(&a).await;
    let uri = format!("/api/v1/projects/{project}/repository");
    let (s, b) = call(
        &a,
        "PUT",
        &uri,
        &t,
        Some(&org),
        Some(json!({ "repository_full_name": "Boredooms/test-demo" })),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{b}");
    assert_eq!(b["repository_full_name"], "Boredooms/test-demo");
    let (_, st) = call(
        &a,
        "GET",
        &format!("/api/v1/integrations/github/status?project_id={project}"),
        &t,
        Some(&org),
        None,
    )
    .await;
    assert_eq!(st["repository"], "Boredooms/test-demo");
    for bad in [
        "no-slash",
        "a/b/c",
        "owner/",
        "/name",
        "ow ner/name",
        "o/n;drop",
    ] {
        let (s, _) = call(
            &a,
            "PUT",
            &uri,
            &t,
            Some(&org),
            Some(json!({ "repository_full_name": bad })),
        )
        .await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{bad}");
    }
    let (s, b) = call(
        &a,
        "PUT",
        &uri,
        &t,
        Some(&org),
        Some(json!({ "repository_full_name": null })),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert!(b["repository_full_name"].is_null());
}
#[tokio::test]
async fn another_tenant_gets_404_for_repository_and_changes() {
    let a = app().await;
    let (_, _, _, project) = seed(&a).await;
    let (_, t2, org2, _) = seed(&a).await;
    let (s, _) = call(
        &a,
        "PUT",
        &format!("/api/v1/projects/{project}/repository"),
        &t2,
        Some(&org2),
        Some(json!({ "repository_full_name": "x/y" })),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = call(
        &a,
        "GET",
        &format!("/api/v1/integrations/github/status?project_id={project}"),
        &t2,
        Some(&org2),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}
#[tokio::test]
async fn enrich_and_pulls_report_not_configured_and_changes_404_for_unknown_release() {
    let a = app().await;
    let (_, t, org, project) = seed(&a).await;
    let (s, b) = call(
        &a,
        "POST",
        "/api/v1/integrations/github/enrich",
        &t,
        Some(&org),
        Some(
            json!({ "project_id": project, "release_id": uuid::Uuid::new_v4(), "pull_number": 1 }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(b["error"]["code"], "github.not_configured");
    let (s, b) = call(
        &a,
        "GET",
        &format!("/api/v1/integrations/github/pulls?project_id={project}"),
        &t,
        Some(&org),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(b["error"]["code"], "github.not_configured");
    let (s, b) = call(
        &a,
        "GET",
        &format!("/api/v1/releases/{}/changes", uuid::Uuid::new_v4()),
        &t,
        Some(&org),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND, "{b}");
}
#[tokio::test]
async fn repository_list_names_the_missing_app_configuration() {
    let a = app().await;
    let (_, t, org, _) = seed(&a).await;
    let (s, b) = call(
        &a,
        "GET",
        "/api/v1/integrations/github/repositories",
        &t,
        Some(&org),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(b["error"]["code"], "github.not_configured");
}
