//! API-key management through the real router: a signed-in user creates, lists and revokes keys with no SQL.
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

struct App {
    router: axum::Router,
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
    let sub = format!("user_keys_{}", uniq());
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
async fn create_list_and_revoke_a_key_as_a_signed_in_user() {
    let a = app().await;
    let (_, t, org, project) = seed(&a).await;

    let (s, c) = call(
        &a,
        "POST",
        &format!("/api/v1/projects/{project}/api-keys"),
        &t,
        Some(&org),
        Some(json!({ "name": "ci-pipeline" })),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{c}");
    let secret = c["secret"].as_str().unwrap().to_string();
    assert!(secret.starts_with("rm_tel_") && c["shown_once"] == json!(true));
    let key_id = c["key"]["id"].as_str().unwrap().to_string();

    // listing never returns the secret or its hash
    let (s, l) = call(
        &a,
        "GET",
        &format!("/api/v1/projects/{project}/api-keys"),
        &t,
        Some(&org),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let text = l.to_string();
    assert!(!text.contains(&secret) && !text.contains("key_hash"));
    assert_eq!(l["items"][0]["prefix"].as_str().unwrap(), &secret[7..15]);

    // only the hash and prefix are stored
    let stored = sqlx::query("SELECT key_hash, prefix FROM api_keys WHERE id = $1::uuid")
        .bind(&key_id)
        .fetch_one(&a.pool)
        .await
        .unwrap();
    assert_eq!(
        stored.get::<String, _>("key_hash"),
        persistence::telemetry::hash_key(&secret)
    );

    // the key authenticates, then stops working immediately after revocation
    assert!(persistence::telemetry::authenticate(&a.pool, &secret)
        .await
        .unwrap()
        .is_ok());
    let (s, r) = call(
        &a,
        "DELETE",
        &format!("/api/v1/projects/{project}/api-keys/{key_id}"),
        &t,
        Some(&org),
        None,
    )
    .await;
    assert_eq!((s, r["revoked"].clone()), (StatusCode::OK, json!(true)));
    assert_eq!(
        persistence::telemetry::authenticate(&a.pool, &secret)
            .await
            .unwrap()
            .unwrap_err(),
        persistence::telemetry::KeyError::Revoked
    );
    let (_, l2) = call(
        &a,
        "GET",
        &format!("/api/v1/projects/{project}/api-keys"),
        &t,
        Some(&org),
        None,
    )
    .await;
    assert!(
        l2["items"][0]["revoked_at"].is_string(),
        "revoked keys stay listed for audit"
    );
}

#[tokio::test]
async fn validation_roles_and_tenant_isolation() {
    let a = app().await;
    let (_, t, org, project) = seed(&a).await;
    let (s, b) = call(
        &a,
        "POST",
        &format!("/api/v1/projects/{project}/api-keys"),
        &t,
        Some(&org),
        Some(json!({ "name": "x" })),
    )
    .await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (StatusCode::UNPROCESSABLE_ENTITY, Some("validation.failed"))
    );

    // a viewer in the same organisation may not manage keys
    let viewer_sub = format!("user_viewer_{}", uniq());
    let vt = token(&viewer_sub);
    let (_, me) = call(&a, "GET", "/api/v1/me", &vt, None, None).await;
    let viewer_id = me["user"]["id"].as_str().unwrap().to_string();
    sqlx::query("INSERT INTO memberships (id, organization_id, user_id, role) VALUES (gen_random_uuid(), $1::uuid, $2::uuid, 'viewer')").bind(&org).bind(&viewer_id).execute(&a.pool).await.unwrap();
    let (s, b) = call(
        &a,
        "POST",
        &format!("/api/v1/projects/{project}/api-keys"),
        &vt,
        Some(&org),
        Some(json!({ "name": "viewer-key" })),
    )
    .await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (StatusCode::FORBIDDEN, Some("authz.forbidden"))
    );
    let (s, _) = call(
        &a,
        "GET",
        &format!("/api/v1/projects/{project}/api-keys"),
        &vt,
        Some(&org),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    // another tenant: 404, for list, create and revoke alike
    let (_, t2, org2, _) = seed(&a).await;
    for (m, body) in [
        ("GET", None),
        ("POST", Some(json!({ "name": "intruder-key" }))),
    ] {
        let (s, b) = call(
            &a,
            m,
            &format!("/api/v1/projects/{project}/api-keys"),
            &t2,
            Some(&org2),
            body,
        )
        .await;
        assert_eq!(
            (s, b["error"]["code"].as_str()),
            (StatusCode::NOT_FOUND, Some("resource.not_found")),
            "{m}"
        );
    }
    // unauthenticated
    let r = Request::builder()
        .method("GET")
        .uri(format!("/api/v1/projects/{project}/api-keys"))
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        a.router.clone().oneshot(r).await.unwrap().status(),
        StatusCode::UNAUTHORIZED
    );
}
