//! GitHub App adapter: JWT shape, installation-token caching and error mapping (recorded shapes), plus an ignored
//! live run against the real app and `Boredooms/test-demo` (the repository comes from `.env`/config, never code).
use integrations::github::{GithubApp, GithubConfig, GithubError};
use jsonwebtoken::jwk::Jwk;
use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use serde_json::{json, Value};
use std::time::Duration;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const KEY: &str = include_str!("../../auth/tests/fixtures/test_key.pem");
const JWK: &str = include_str!("../../auth/tests/fixtures/test_key.jwk.json");

fn app(server: &MockServer) -> GithubApp {
    GithubApp::new(GithubConfig {
        app_id: "424242".into(),
        private_key_pem: KEY.into(),
        api_url: server.uri(),
        timeout: Duration::from_secs(2),
    })
    .unwrap()
}

fn expires_in(secs: i64) -> String {
    // RFC3339 UTC "now + secs" without chrono
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
        + secs;
    let (days, rem) = (t.div_euclid(86_400), t.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

#[test]
fn the_app_jwt_is_rs256_with_iss_a_backdated_iat_and_a_short_lifetime() {
    let server = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(MockServer::start());
    let a = app(&server);
    let now = 1_800_000_000;
    let jwt = a.app_jwt_at(now).unwrap();
    let jwk: Jwk = serde_json::from_str(JWK).unwrap();
    let mut v = Validation::new(Algorithm::RS256);
    v.validate_exp = false;
    v.set_required_spec_claims(&["iss", "exp"]);
    let data = decode::<Value>(&jwt, &DecodingKey::from_jwk(&jwk).unwrap(), &v).unwrap();
    assert_eq!(data.header.alg, Algorithm::RS256);
    assert_eq!(data.claims["iss"], "424242");
    let (iat, exp) = (
        data.claims["iat"].as_i64().unwrap(),
        data.claims["exp"].as_i64().unwrap(),
    );
    assert_eq!(iat, now - 60, "backdated for clock skew");
    assert_eq!(exp, now + 540, "9 minutes ahead");
    assert!(exp - iat <= 600, "GitHub rejects anything over 10 minutes");
}

#[tokio::test]
async fn an_invalid_private_key_is_reported_by_name_not_value() {
    let err = GithubApp::new(GithubConfig {
        app_id: "1".into(),
        private_key_pem: "not a key".into(),
        api_url: "http://x".into(),
        timeout: Duration::from_secs(1),
    })
    .unwrap_err();
    assert_eq!(err, GithubError::InvalidKey);
    assert!(
        err.to_string().contains("GITHUB_PRIVATE_KEY") && !err.to_string().contains("not a key")
    );
}

#[tokio::test]
async fn literal_backslash_n_sequences_in_the_pem_are_accepted() {
    let server = MockServer::start().await;
    let one_line = KEY.trim().replace('\n', "\\n");
    assert!(GithubApp::new(GithubConfig {
        app_id: "1".into(),
        private_key_pem: one_line,
        api_url: server.uri(),
        timeout: Duration::from_secs(1)
    })
    .is_ok());
}

#[tokio::test]
async fn installation_tokens_are_cached_and_refreshed_before_they_expire() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/app/installations/7/access_tokens"))
        .and(header("x-github-api-version", "2022-11-28"))
        .respond_with(
            ResponseTemplate::new(201)
                .set_body_json(json!({ "token": "ghs_first", "expires_at": expires_in(3600) })),
        )
        .up_to_n_times(1)
        .expect(1)
        .mount(&server)
        .await;
    let a = app(&server);
    assert_eq!(a.installation_token(7).await.unwrap().expose(), "ghs_first");
    assert_eq!(
        a.installation_token(7).await.unwrap().expose(),
        "ghs_first",
        "second call served from memory"
    );

    // a token that GitHub says is about to expire is not reused
    let server2 = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/app/installations/9/access_tokens"))
        .respond_with(
            ResponseTemplate::new(201)
                .set_body_json(json!({ "token": "ghs_short", "expires_at": expires_in(30) })),
        )
        .expect(2)
        .mount(&server2)
        .await;
    let b = app(&server2);
    b.installation_token(9).await.unwrap();
    b.installation_token(9).await.unwrap();
}

#[tokio::test]
async fn tokens_are_per_installation_and_never_printed() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(201).set_body_json(
                json!({ "token": "ghs_secret_value", "expires_at": expires_in(3600) }),
            ),
        )
        .expect(2)
        .mount(&server)
        .await;
    let a = app(&server);
    let t1 = a.installation_token(1).await.unwrap();
    let _t2 = a.installation_token(2).await.unwrap();
    assert!(!format!("{t1:?}").contains("ghs_secret_value"));
    assert!(!format!("{a:?}").contains("ghs_secret_value") && !format!("{a:?}").contains("BEGIN"));
}

#[tokio::test]
async fn repo_installation_distinguishes_not_installed_from_failures() {
    let server = MockServer::start().await;
    Mock::given(method("GET")).and(path("/repos/acme/widgets/installation")).respond_with(ResponseTemplate::new(200).set_body_json(json!({
        "id": 55, "account": { "login": "acme" }, "repository_selection": "selected", "permissions": { "contents": "read" }, "events": ["pull_request", "push"] }))).mount(&server).await;
    Mock::given(method("GET"))
        .and(path("/repos/acme/missing/installation"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/repos/acme/forbidden/installation"))
        .respond_with(ResponseTemplate::new(401))
        .mount(&server)
        .await;
    let a = app(&server);
    let inst = a
        .repo_installation("acme", "widgets")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (
            inst.id,
            inst.account.as_str(),
            inst.repository_selection.as_str()
        ),
        (55, "acme", "selected")
    );
    assert_eq!(
        a.repo_installation("acme", "missing").await.unwrap(),
        None,
        "not installed is a normal answer"
    );
    assert_eq!(
        a.repo_installation("acme", "forbidden").await.unwrap_err(),
        GithubError::Unauthorized
    );
}

#[tokio::test]
async fn http_failures_map_to_classes_including_secondary_rate_limits() {
    for (status, expect) in [
        (401u16, GithubError::Unauthorized),
        (404, GithubError::NotFound),
        (503, GithubError::Unavailable(503)),
    ] {
        let s = MockServer::start().await;
        Mock::given(path("/app"))
            .respond_with(ResponseTemplate::new(status))
            .mount(&s)
            .await;
        assert_eq!(app(&s).app_info().await.unwrap_err(), expect);
    }
    let s = MockServer::start().await;
    Mock::given(path("/app"))
        .respond_with(
            ResponseTemplate::new(403)
                .insert_header("x-ratelimit-remaining", "0")
                .insert_header("retry-after", "30"),
        )
        .mount(&s)
        .await;
    assert_eq!(
        app(&s).app_info().await.unwrap_err(),
        GithubError::RateLimited {
            retry_after: Some(Duration::from_secs(30))
        }
    );
    let s = MockServer::start().await;
    Mock::given(path("/app"))
        .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_millis(600)))
        .mount(&s)
        .await;
    let a = GithubApp::new(GithubConfig {
        app_id: "1".into(),
        private_key_pem: KEY.into(),
        api_url: s.uri(),
        timeout: Duration::from_millis(100),
    })
    .unwrap();
    assert_eq!(a.app_info().await.unwrap_err(), GithubError::Timeout);
}

#[tokio::test]
#[ignore = "talks to the real GitHub API with the app credentials from .env"]
async fn live_app_installation_token_pulls_checks_and_webhook_deliveries() {
    let _ = dotenvy::from_path("../../.env");
    let app = GithubApp::new(GithubConfig {
        app_id: std::env::var("GITHUB_APP_ID").expect("GITHUB_APP_ID"),
        private_key_pem: std::env::var("GITHUB_PRIVATE_KEY").expect("GITHUB_PRIVATE_KEY"),
        api_url: "https://api.github.com".into(),
        timeout: Duration::from_secs(20),
    })
    .unwrap();
    let info = app.app_info().await.unwrap();
    println!("app: {} (id {})", info["slug"], info["id"]);
    let repo =
        std::env::var("GITHUB_DEMO_REPOSITORY").unwrap_or_else(|_| "Boredooms/test-demo".into());
    let (owner, name) = repo.split_once('/').unwrap();
    let inst = app
        .repo_installation(owner, name)
        .await
        .unwrap()
        .expect("the app must be installed on the demo repository");
    println!(
        "installation {} on {} ({})",
        inst.id, inst.account, inst.repository_selection
    );
    let token = app.installation_token(inst.id).await.unwrap();
    let again = app.installation_token(inst.id).await.unwrap();
    assert_eq!(token.expose(), again.expose(), "cached");
    let pulls = app.list_pulls(&token, owner, name, 5).await.unwrap();
    println!("pull requests visible: {}", pulls.len());
    let deliveries = app.hook_deliveries(10).await.unwrap();
    println!(
        "recent webhook deliveries recorded by GitHub: {}",
        deliveries.len()
    );
    for d in deliveries.iter().take(5) {
        println!(
            "  {} {} status={} {}",
            d["event"], d["action"], d["status_code"], d["delivered_at"]
        );
    }
}
