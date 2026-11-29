//! The Flagsmith connection as a signed-in user sees it: no SQL, token verified live before it is stored,
//! sealed at rest, never returned. Offline checks run everywhere; the live test uses the real Flagsmith API.
use auth::ClerkVerifier;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use control_plane::{router, AppState};
use http_body_util::BodyExt;
use jsonwebtoken::jwk::{Jwk, JwkSet};
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use serde_json::{json, Value};
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};
use std::sync::Arc;
use tower::ServiceExt;

const ISS: &str = "https://test.clerk.accounts.dev";
const KEY: &[u8] = include_bytes!("../../../crates/auth/tests/fixtures/test_key.pem");
const JWK: &str = include_str!("../../../crates/auth/tests/fixtures/test_key.jwk.json");
const ENC_KEY: &str = "MDEyMzQ1Njc4OWFiY2RlZjAxMjM0NTY3ODlhYmNkZWY=";

struct App {
    router: axum::Router,
    pool: PgPool,
}

async fn app() -> App {
    let _ = dotenvy::from_path("../../.env");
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
        secrets: integrations::secrets::SecretBox::from_base64(ENC_KEY, 1).unwrap(),
        flagsmith_url: std::env::var("FLAGSMITH_API_URL")
            .unwrap_or_else(|_| "https://api.flagsmith.com".into()),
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
    org: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let r = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", format!("Bearer {tok}"))
        .header("x-organization-id", org);
    let req = match body {
        Some(b) => r
            .header("content-type", "application/json")
            .body(Body::from(b.to_string()))
            .unwrap(),
        None => r.body(Body::empty()).unwrap(),
    };
    let resp = a.router.clone().oneshot(req).await.unwrap();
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

/// A fresh org owner with one project. Returns (token, org id, project id).
async fn seed(a: &App) -> (String, String, String) {
    let sub = format!("user_fs_{}", uniq());
    let t = token(&sub);
    let r = Request::builder()
        .method("POST")
        .uri("/api/v1/organizations")
        .header("authorization", format!("Bearer {t}"))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({ "name": "PayFlow", "slug": format!("payflow-{}", uniq()) }).to_string(),
        ))
        .unwrap();
    let resp = a.router.clone().oneshot(r).await.unwrap();
    let org: Value =
        serde_json::from_slice(&resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let org_id = org["organization_id"].as_str().unwrap().to_string();
    let (_, p) = call(
        a,
        "POST",
        "/api/v1/projects",
        &t,
        &org_id,
        Some(json!({ "name": "proj_payflow", "slug": format!("pf-{}", uniq()) })),
    )
    .await;
    (t, org_id, p["id"].as_str().unwrap().to_string())
}

#[tokio::test]
async fn validation_permissions_and_not_connected_states() {
    let a = app().await;
    let (t, org, project) = seed(&a).await;
    // too short to be a Flagsmith key: rejected before any network call
    let (s, b) = call(
        &a,
        "POST",
        "/api/v1/integrations/flagsmith",
        &t,
        &org,
        Some(json!({ "project_id": project, "token": "short", "environment": "Development" })),
    )
    .await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (StatusCode::UNPROCESSABLE_ENTITY, Some("validation.failed"))
    );
    // unknown fields are refused
    let (s, _) = call(&a, "POST", "/api/v1/integrations/flagsmith", &t, &org, Some(json!({ "project_id": project, "token": "x".repeat(20), "environment": "d", "role": "admin" }))).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    // nothing connected yet
    let (s, b) = call(
        &a,
        "GET",
        &format!("/api/v1/integrations/flagsmith?project_id={project}"),
        &t,
        &org,
        None,
    )
    .await;
    assert_eq!((s, b["connected"].clone()), (StatusCode::OK, json!(false)));
    for (m, path, body) in [
        (
            "POST",
            "/api/v1/integrations/flagsmith/test".to_string(),
            Some(json!({ "project_id": project })),
        ),
        (
            "GET",
            format!("/api/v1/integrations/flagsmith/inventory?project_id={project}"),
            None,
        ),
        (
            "POST",
            format!("/api/v1/projects/{project}/flagsmith/provision"),
            Some(
                json!({ "feature_key": "release_payment_v2", "segment_key": "payment_v2_canary" }),
            ),
        ),
    ] {
        let (s, b) = call(&a, m, &path, &t, &org, body).await;
        assert_eq!(
            (s, b["error"]["code"].as_str()),
            (StatusCode::NOT_FOUND, Some("integration.not_connected")),
            "{path}"
        );
    }
    // project mapping validates the business metric shape
    let (s, b) = call(
        &a,
        "PUT",
        &format!("/api/v1/projects/{project}/mapping"),
        &t,
        &org,
        Some(json!({ "business_metric": "Payment Failed" })),
    )
    .await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (StatusCode::UNPROCESSABLE_ENTITY, Some("validation.failed"))
    );
    let (s, b) = call(&a, "PUT", &format!("/api/v1/projects/{project}/mapping"), &t, &org, Some(json!({ "flagsmith_project_id": 57058, "flagsmith_environment": "Development", "business_metric": "payment.failed" }))).await;
    assert_eq!(s, StatusCode::OK, "{b}");
    assert_eq!(
        (
            b["settings"]["flagsmith_project_id"].clone(),
            b["settings"]["business_metric"].clone()
        ),
        (json!(57058), json!("payment.failed"))
    );
    // another tenant cannot map this project: 404, not 403
    let (t2, org2, _) = seed(&a).await;
    let (s, b) = call(
        &a,
        "PUT",
        &format!("/api/v1/projects/{project}/mapping"),
        &t2,
        &org2,
        Some(json!({ "business_metric": "payment.failed" })),
    )
    .await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (StatusCode::NOT_FOUND, Some("resource.not_found"))
    );
}

#[tokio::test]
#[ignore = "talks to the real Flagsmith API with the organisation key from .env"]
async fn a_signed_in_user_connects_flagsmith_end_to_end_with_no_sql() {
    let a = app().await;
    let real = std::env::var("FLAGSMITH_ORGANIZATION_TOKEN").expect("FLAGSMITH_ORGANIZATION_TOKEN");
    let (t, org, project) = seed(&a).await;

    // A wrong token is rejected by Flagsmith itself, and nothing is stored.
    let (s, b) = call(&a, "POST", "/api/v1/integrations/flagsmith", &t, &org, Some(json!({ "project_id": project, "token": "not-a-real-flagsmith-key-0000", "environment": "Development" }))).await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            Some("integration.invalid_credentials")
        ),
        "{b}"
    );
    let n: i64 = sqlx::query("SELECT count(*) AS c FROM integrations WHERE project_id = $1::uuid")
        .bind(&project)
        .fetch_one(&a.pool)
        .await
        .unwrap()
        .get("c");
    assert_eq!(n, 0, "an unverified token is never recorded");

    // A real token but a missing environment is refused with the choices.
    let (s, b) = call(
        &a,
        "POST",
        "/api/v1/integrations/flagsmith",
        &t,
        &org,
        Some(json!({ "project_id": project, "token": real, "environment": "Nope" })),
    )
    .await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            Some("integration.environment_not_found")
        )
    );
    assert!(b["error"]["details"].to_string().contains("Development"));

    // Connect.
    let (s, b) = call(
        &a,
        "POST",
        "/api/v1/integrations/flagsmith",
        &t,
        &org,
        Some(json!({ "project_id": project, "token": real, "environment": "Development" })),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{b}");
    assert_eq!(
        (
            b["integration"]["status"].as_str(),
            b["integration"]["external_project_id"].as_str(),
            b["integration"]["external_environment"].as_str()
        ),
        (Some("connected"), Some("57058"), Some("Development"))
    );
    assert!(
        !b.to_string().contains(&real),
        "the token must never be returned"
    );
    assert_eq!(
        b["integration"]["credential_prefix"].as_str().unwrap(),
        &real[real.len() - 4..]
    );

    // At rest: ciphertext only, and the project settings were filled in for the rollout path.
    let row = sqlx::query("SELECT credential_ciphertext, credential_nonce, credential_key_version FROM integrations WHERE project_id = $1::uuid").bind(&project).fetch_one(&a.pool).await.unwrap();
    let ct: Vec<u8> = row.get("credential_ciphertext");
    assert!(!String::from_utf8_lossy(&ct).contains(&real) && ct.len() > real.len());
    assert_eq!(
        (
            row.get::<Vec<u8>, _>("credential_nonce").len(),
            row.get::<i16, _>("credential_key_version")
        ),
        (12, 1)
    );
    let settings: Value = sqlx::query("SELECT settings FROM projects WHERE id = $1::uuid")
        .bind(&project)
        .fetch_one(&a.pool)
        .await
        .unwrap()
        .get("settings");
    assert_eq!(
        (
            settings["flagsmith_project_id"].clone(),
            settings["flagsmith_environment"].clone()
        ),
        (json!(57058), json!("Development"))
    );
    let audit: i64 = sqlx::query("SELECT count(*) AS c FROM audit_logs WHERE organization_id = $1::uuid AND action = 'integration.connected'").bind(&org).fetch_one(&a.pool).await.unwrap().get("c");
    assert_eq!(audit, 1);
    let leaked: i64 = sqlx::query("SELECT count(*) AS c FROM audit_logs WHERE organization_id = $1::uuid AND (before::text LIKE '%' || $2 || '%' OR after::text LIKE '%' || $2 || '%')").bind(&org).bind(&real).fetch_one(&a.pool).await.unwrap().get("c");
    assert_eq!(leaked, 0, "the credential must not appear in the audit log");

    // Status, live test and inventory read through the stored (decrypted) credential.
    let (_, st) = call(
        &a,
        "GET",
        &format!("/api/v1/integrations/flagsmith?project_id={project}"),
        &t,
        &org,
        None,
    )
    .await;
    assert_eq!(st["connected"], json!(true));
    let (s, tst) = call(
        &a,
        "POST",
        "/api/v1/integrations/flagsmith/test",
        &t,
        &org,
        Some(json!({ "project_id": project })),
    )
    .await;
    assert_eq!(
        (s, tst["ok"].clone(), tst["status"].clone()),
        (StatusCode::OK, json!(true), json!("connected")),
        "{tst}"
    );
    let (s, inv) = call(
        &a,
        "GET",
        &format!("/api/v1/integrations/flagsmith/inventory?project_id={project}"),
        &t,
        &org,
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{inv}");
    assert!(
        inv["features"].to_string().contains("release_payment_v2")
            && inv["segments"].to_string().contains("payment_v2_canary")
    );

    // Provision (idempotent) and read back.
    let (s, p) = call(
        &a,
        "POST",
        &format!("/api/v1/projects/{project}/flagsmith/provision"),
        &t,
        &org,
        Some(json!({ "feature_key": "release_payment_v2", "segment_key": "payment_v2_canary" })),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{p}");
    assert_eq!(
        (
            p["verified"].clone(),
            p["override"]["enabled"].clone(),
            p["feature"]["created"].clone()
        ),
        (json!(true), json!(true), json!(false))
    );

    // Disconnect wipes the credential.
    let id = st["integration"]["id"].as_str().unwrap().to_string();
    let (s, d) = call(
        &a,
        "DELETE",
        &format!("/api/v1/integrations/{id}"),
        &t,
        &org,
        None,
    )
    .await;
    assert_eq!(
        (s, d["disconnected"].clone()),
        (StatusCode::OK, json!(true))
    );
    let wiped: Option<Vec<u8>> =
        sqlx::query("SELECT credential_ciphertext FROM integrations WHERE id = $1::uuid")
            .bind(&id)
            .fetch_one(&a.pool)
            .await
            .unwrap()
            .get("credential_ciphertext");
    assert!(wiped.is_none());
    let (_, after) = call(
        &a,
        "GET",
        &format!("/api/v1/integrations/flagsmith?project_id={project}"),
        &t,
        &org,
        None,
    )
    .await;
    assert_eq!(after["connected"], json!(false));
}
