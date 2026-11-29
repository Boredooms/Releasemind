//! Real GitHub end to end: opens a pull request on the configured repository as the ReleaseMind GitHub App, lets
//! GitHub deliver the webhook to the hosted ingress, then enriches the release from the stored delivery on hosted
//! Supabase. Also asks GitHub to redeliver the same delivery and checks it is stored once.
//! Ignored by default. Run with:
//! `cargo test -p release-orchestrator --test live_github -- --ignored --nocapture`
//! Reads the repository from `GITHUB_TEST_REPOSITORY` (default `Boredooms/test-demo`); nothing else is hardcoded.
use base64::Engine;
use domain::{OrganizationScope, Role};
use integrations::github::{GithubApp, GithubConfig};
use persistence::audit::Actor;
use persistence::releases::{create_release, NewRelease};
use persistence::{github as store, identity, projects};
use serde_json::{json, Value};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::Row;
use std::str::FromStr;
use std::time::Duration;
use uuid::Uuid;

#[tokio::test]
#[ignore = "opens a real pull request and uses hosted Supabase, GitHub and the Render ingress"]
async fn live_pull_request_webhook_enriches_a_release() {
    let _ = dotenvy::from_path("../../.env");
    let repo =
        std::env::var("GITHUB_TEST_REPOSITORY").unwrap_or_else(|_| "Boredooms/test-demo".into());
    let (owner_name, repo_name) = repo.split_once('/').expect("owner/name");
    let pool = PgPoolOptions::new()
        .max_connections(3)
        .connect_with(
            PgConnectOptions::from_str(&std::env::var("DATABASE_URL").unwrap())
                .unwrap()
                .statement_cache_capacity(0),
        )
        .await
        .expect("hosted database");
    let gh = GithubApp::new(GithubConfig {
        app_id: std::env::var("GITHUB_APP_ID").unwrap(),
        private_key_pem: std::env::var("GITHUB_PRIVATE_KEY").unwrap(),
        api_url: "https://api.github.com".into(),
        timeout: Duration::from_secs(20),
    })
    .unwrap();
    let inst = gh
        .repo_installation(owner_name, repo_name)
        .await
        .unwrap()
        .expect("app installed on the test repository");
    let token = gh.installation_token(inst.id).await.unwrap();
    let http = reqwest::Client::builder()
        .user_agent("ReleaseMind-live-test")
        .timeout(Duration::from_secs(20))
        .build()
        .unwrap();
    let api = |path: &str| format!("https://api.github.com/repos/{owner_name}/{repo_name}{path}");
    let send = |rb: reqwest::RequestBuilder| {
        rb.bearer_auth(token.expose())
            .header("accept", "application/vnd.github+json")
            .header("x-github-api-version", "2022-11-28")
    };

    // A project mapped to the repository, with an open release for the webhook to attach to.
    let tag = &Uuid::new_v4().simple().to_string()[..8];
    let uid = identity::upsert_user(
        &pool,
        &format!("user_live_gh_{tag}"),
        "release.manager@payflow.example",
        Some("Maya Chen"),
    )
    .await
    .unwrap()
    .id;
    let org = identity::create_organization(&pool, uid, "PayFlow", &format!("payflow-gh-{tag}"))
        .await
        .unwrap();
    let scope = OrganizationScope::new(org.organization_id);
    let owner = Actor::User {
        id: uid,
        role: Role::Owner,
    };
    let project = projects::create_project(
        &pool,
        scope,
        &owner,
        "proj_payflow",
        &format!("proj-gh-{tag}"),
        None,
    )
    .await
    .unwrap();
    let project_id: Uuid = project["id"].as_str().unwrap().parse().unwrap();
    store::set_repository(&pool, scope, &owner, project_id, Some(&repo))
        .await
        .unwrap();
    let mut n = NewRelease::with_defaults(project_id, "Payment Engine V2", "production");
    n.flags = vec![(
        "release_payment_v2".into(),
        Some("payment_v2_canary".into()),
    )];
    let release = create_release(&pool, scope, &owner, n).await.unwrap();
    let release_id: Uuid = release["id"].as_str().unwrap().parse().unwrap();

    // Real branch, commit and pull request.
    let default_branch: Value = send(http.get(api("")))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let base = default_branch["default_branch"]
        .as_str()
        .unwrap()
        .to_string();
    let base_ref: Value = send(http.get(api(&format!("/git/ref/heads/{base}"))))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let base_sha = base_ref["object"]["sha"].as_str().unwrap().to_string();
    let branch = format!("releasemind-live-{tag}");
    let r = send(http.post(api("/git/refs")))
        .json(&json!({ "ref": format!("refs/heads/{branch}"), "sha": base_sha }))
        .send()
        .await
        .unwrap();
    assert!(r.status().is_success(), "create branch: {}", r.status());
    let content = base64::engine::general_purpose::STANDARD
        .encode(format!("Payment Engine V2 live check {tag}\n"));
    let r = send(http.put(api(&format!("/contents/live-check/{tag}.txt")))).json(&json!({ "message": format!("Add live check {tag}"), "content": content, "branch": branch })).send().await.unwrap();
    assert!(r.status().is_success(), "commit file: {}", r.status());
    let pr: Value = send(http.post(api("/pulls"))).json(&json!({ "title": format!("Payment Engine V2 live check {tag}"), "head": branch, "base": base, "body": "Opened by the ReleaseMind live test." })).send().await.unwrap().json().await.unwrap();
    let number = pr["number"].as_i64().expect("pull request number");
    println!("opened {repo}#{number}");

    // GitHub delivers the webhook to the ingress; wait for the processor to see it.
    let mut linked = false;
    for _ in 0..45 {
        for d in store::claim_deliveries(&pool, 10).await.unwrap() {
            let outcome = store::process_delivery(&pool, &d).await.unwrap();
            println!("delivery {} {} -> {outcome:?}", d.delivery_id, d.event_type);
        }
        let changes = store::list_changes(&pool, scope, release_id).await.unwrap();
        if changes.iter().any(|c| c["pr_number"] == number) {
            linked = true;
            break;
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
    assert!(
        linked,
        "no release_changes row for #{number}; the webhook did not reach or enrich"
    );
    let changes = store::list_changes(&pool, scope, release_id).await.unwrap();
    let c = changes.iter().find(|c| c["pr_number"] == number).unwrap();
    println!("release change: {c}");
    assert_eq!(c["pr_state"], "open");
    assert_eq!(c["base_branch"], base);

    // Replay protection: GitHub redelivers the same delivery GUID; it must stay one stored row.
    let deliveries = gh.hook_deliveries(30).await.unwrap();
    let pr_delivery = deliveries
        .iter()
        .find(|d| d["event"] == "pull_request")
        .expect("a pull_request delivery");
    assert_eq!(
        pr_delivery["status_code"], 202,
        "ingress accepted the real delivery: {pr_delivery}"
    );
    let guid = pr_delivery["guid"].as_str().unwrap().to_string();
    let jwt = gh.app_jwt_at(chrono::Utc::now().timestamp()).unwrap();
    let redeliver = http
        .post(format!(
            "https://api.github.com/app/hook/deliveries/{}/attempts",
            pr_delivery["id"]
        ))
        .bearer_auth(jwt)
        .header("accept", "application/vnd.github+json")
        .send()
        .await
        .unwrap();
    assert!(
        redeliver.status().is_success(),
        "redeliver: {}",
        redeliver.status()
    );
    tokio::time::sleep(Duration::from_secs(8)).await;
    let stored: i64 = sqlx::query("SELECT count(*) AS n FROM webhook_deliveries WHERE provider = 'github' AND delivery_id = $1")
        .persistent(false)
        .bind(&guid)
        .fetch_one(&pool)
        .await
        .unwrap()
        .get("n");
    assert_eq!(stored, 1, "a redelivered GUID must not create a second row");

    // Leave the repository tidy: close the pull request and delete the branch.
    let _ = send(http.patch(api(&format!("/pulls/{number}"))))
        .json(&json!({ "state": "closed" }))
        .send()
        .await;
    let _ = send(http.delete(api(&format!("/git/refs/heads/{branch}"))))
        .send()
        .await;
}
