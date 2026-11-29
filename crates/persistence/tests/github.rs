//! GitHub enrichment against a real PostgreSQL, using GitHub's real webhook payload shapes.
use domain::{OrganizationScope, Role};
use persistence::audit::Actor;
use persistence::error::RepoError;
use persistence::github::{self, Delivery, Processed};
use persistence::releases::{create_release, NewRelease};
use persistence::{identity, projects};
use serde_json::{json, Value};
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};
use uuid::Uuid;

fn tag() -> String {
    Uuid::new_v4().simple().to_string()[..10].to_string()
}

struct World {
    pool: PgPool,
    scope: OrganizationScope,
    owner: Actor,
    project: Uuid,
    release: Uuid,
    repo: String,
}

async fn pool() -> PgPool {
    let url = std::env::var("TEST_DATABASE_URL")
        .unwrap_or_else(|_| "postgres://releasemind:releasemind@localhost:5432/releasemind".into());
    let pool = PgPoolOptions::new()
        .max_connections(4)
        .connect(&url)
        .await
        .expect("run `docker compose up -d`");
    persistence::MIGRATOR.run(&pool).await.unwrap();
    pool
}

/// An org whose project tracks `repo`, with one draft release.
async fn world_for(pool: &PgPool, repo: &str) -> World {
    let uid = identity::upsert_user(pool, &format!("user_{}", tag()), "owner@example.test", None)
        .await
        .unwrap()
        .id;
    let m = identity::create_organization(pool, uid, "PayFlow", &format!("payflow-{}", tag()))
        .await
        .unwrap();
    let scope = OrganizationScope::new(m.organization_id);
    let owner = Actor::User {
        id: uid,
        role: Role::Owner,
    };
    let p = projects::create_project(
        pool,
        scope,
        &owner,
        "proj_payflow",
        &format!("proj-{}", tag()),
        None,
    )
    .await
    .unwrap();
    let project: Uuid = p["id"].as_str().unwrap().parse().unwrap();
    github::set_repository(pool, scope, &owner, project, Some(repo))
        .await
        .unwrap();
    let mut n = NewRelease::with_defaults(
        project,
        &format!("Payment Engine V2 {}", tag()),
        "production",
    );
    n.flags = vec![("release_payment_v2".into(), None)];
    let rel = create_release(pool, scope, &owner, n).await.unwrap();
    World {
        pool: pool.clone(),
        scope,
        owner,
        project,
        release: rel["id"].as_str().unwrap().parse().unwrap(),
        repo: repo.into(),
    }
}

async fn world() -> World {
    let pool = pool().await;
    let repo = format!("acme/payments-{}", tag());
    world_for(&pool, &repo).await
}

async fn deliver(pool: &PgPool, event: &str, payload: Value, signature_valid: bool) -> Delivery {
    let id = Uuid::now_v7();
    let delivery_id = format!("d-{}", Uuid::new_v4());
    sqlx::query("INSERT INTO webhook_deliveries (id, provider, delivery_id, event_type, payload, signature_valid) VALUES ($1,'github',$2,$3,$4,$5)")
        .bind(id).bind(&delivery_id).bind(event).bind(&payload).bind(signature_valid).execute(pool).await.unwrap();
    Delivery {
        id,
        event_type: event.into(),
        delivery_id,
        payload,
    }
}

fn pr_payload(repo: &str, action: &str, number: i64, sha: &str, merged: bool) -> Value {
    json!({ "action": action, "number": number, "repository": { "full_name": repo }, "installation": { "id": 187103118 },
        "pull_request": { "number": number, "title": "Move payment capture to the v2 engine", "state": if action == "closed" { "closed" } else { "open" },
            "merged": merged, "merged_at": if merged { json!("2026-11-29T12:00:00Z") } else { Value::Null },
            "html_url": format!("https://github.com/{repo}/pull/{number}"), "user": { "login": "Boredooms" },
            "head": { "sha": sha, "ref": "feature/v2" }, "base": { "ref": "main" }, "additions": 120, "deletions": 14, "changed_files": 7 } })
}

fn check_payload(repo: &str, sha: &str, id: i64, status: &str, conclusion: Option<&str>) -> Value {
    json!({ "action": "completed", "repository": { "full_name": repo }, "check_run": { "id": id, "name": "build", "head_sha": sha, "status": status, "conclusion": conclusion, "html_url": "https://github.com/x/runs/1" } })
}

fn run_payload(repo: &str, sha: &str, id: i64, status: &str, conclusion: Option<&str>) -> Value {
    json!({ "action": "completed", "repository": { "full_name": repo }, "workflow_run": { "id": id, "name": "ci", "head_sha": sha, "status": status, "conclusion": conclusion, "event": "pull_request", "html_url": "https://github.com/x/actions/runs/1" } })
}

async fn changes(w: &World) -> Vec<Value> {
    github::list_changes(&w.pool, w.scope, w.release)
        .await
        .unwrap()
}

#[tokio::test]
async fn an_opened_pull_request_is_linked_to_the_projects_open_release() {
    let w = world().await;
    let d = deliver(
        &w.pool,
        "pull_request",
        pr_payload(&w.repo, "opened", 7, "a1b2c3d4", false),
        true,
    )
    .await;
    assert_eq!(
        github::process_delivery(&w.pool, &d).await.unwrap(),
        Processed::Linked(1)
    );
    let c = &changes(&w).await[0];
    assert_eq!(
        (
            c["pr_number"].clone(),
            c["commit_sha"].clone(),
            c["author"].clone(),
            c["pr_state"].clone()
        ),
        (
            json!(7),
            json!("a1b2c3d4"),
            json!("Boredooms"),
            json!("open")
        )
    );
    assert_eq!(
        (
            c["additions"].clone(),
            c["deletions"].clone(),
            c["files_changed"].clone(),
            c["base_branch"].clone()
        ),
        (json!(120), json!(14), json!(7), json!("main"))
    );
    assert_eq!(
        c["ci_status"], "unknown",
        "no checks seen yet: unknown, not success"
    );
    let processed: (Option<Uuid>, bool) = {
        let r = sqlx::query("SELECT organization_id, processed_at IS NOT NULL AS done FROM webhook_deliveries WHERE id = $1").bind(d.id).fetch_one(&w.pool).await.unwrap();
        (r.get("organization_id"), r.get("done"))
    };
    assert_eq!(
        processed,
        (Some(w.scope.id()), true),
        "the delivery is attributed to its tenant once resolved"
    );
    let audit: i64 = sqlx::query("SELECT count(*) AS c FROM audit_logs WHERE release_id = $1 AND action = 'release.change_linked'").bind(w.release).fetch_one(&w.pool).await.unwrap().get("c");
    assert_eq!(audit, 1);
}

#[tokio::test]
async fn replays_and_edits_update_in_place_a_new_commit_adds_a_row() {
    let w = world().await;
    let a = deliver(
        &w.pool,
        "pull_request",
        pr_payload(&w.repo, "opened", 7, "sha-one", false),
        true,
    )
    .await;
    github::process_delivery(&w.pool, &a).await.unwrap();
    // same content again as a different delivery (e.g. GitHub redelivery under a new id): still one row, no second audit entry
    let b = deliver(
        &w.pool,
        "pull_request",
        pr_payload(&w.repo, "edited", 7, "sha-one", false),
        true,
    )
    .await;
    github::process_delivery(&w.pool, &b).await.unwrap();
    assert_eq!(changes(&w).await.len(), 1);
    let audit: i64 = sqlx::query("SELECT count(*) AS c FROM audit_logs WHERE release_id = $1 AND action = 'release.change_linked'").bind(w.release).fetch_one(&w.pool).await.unwrap().get("c");
    assert_eq!(audit, 1);
    // a push to the branch changes the head commit: a second change row
    let c = deliver(
        &w.pool,
        "pull_request",
        pr_payload(&w.repo, "synchronize", 7, "sha-two", false),
        true,
    )
    .await;
    github::process_delivery(&w.pool, &c).await.unwrap();
    assert_eq!(changes(&w).await.len(), 2);
    // merged
    let m = deliver(
        &w.pool,
        "pull_request",
        pr_payload(&w.repo, "closed", 7, "sha-two", true),
        true,
    )
    .await;
    github::process_delivery(&w.pool, &m).await.unwrap();
    let rows = changes(&w).await;
    assert_eq!(
        rows.iter().find(|r| r["commit_sha"] == "sha-two").unwrap()["pr_state"],
        "merged"
    );
    assert_eq!(
        rows.iter().find(|r| r["commit_sha"] == "sha-one").unwrap()["pr_state"],
        "open",
        "the older commit row is untouched"
    );
}

#[tokio::test]
async fn check_runs_and_workflow_runs_roll_up_into_ci_status() {
    let w = world().await;
    let sha = "ci-sha-1";
    github::process_delivery(
        &w.pool,
        &deliver(
            &w.pool,
            "pull_request",
            pr_payload(&w.repo, "opened", 9, sha, false),
            true,
        )
        .await,
    )
    .await
    .unwrap();
    // a running check keeps it pending
    github::process_delivery(
        &w.pool,
        &deliver(
            &w.pool,
            "check_run",
            check_payload(&w.repo, sha, 11, "in_progress", None),
            true,
        )
        .await,
    )
    .await
    .unwrap();
    assert_eq!(changes(&w).await[0]["ci_status"], "pending");
    // the same check completes successfully (merged by id, not duplicated)
    github::process_delivery(
        &w.pool,
        &deliver(
            &w.pool,
            "check_run",
            check_payload(&w.repo, sha, 11, "completed", Some("success")),
            true,
        )
        .await,
    )
    .await
    .unwrap();
    github::process_delivery(
        &w.pool,
        &deliver(
            &w.pool,
            "workflow_run",
            run_payload(&w.repo, sha, 21, "completed", Some("success")),
            true,
        )
        .await,
    )
    .await
    .unwrap();
    let c = changes(&w).await.remove(0);
    assert_eq!(c["ci_status"], "success");
    assert_eq!(
        (
            c["checks"].as_array().unwrap().len(),
            c["workflow_runs"].as_array().unwrap().len()
        ),
        (1, 1)
    );
    // a failing workflow turns the roll-up to failure
    github::process_delivery(
        &w.pool,
        &deliver(
            &w.pool,
            "workflow_run",
            run_payload(&w.repo, sha, 22, "completed", Some("failure")),
            true,
        )
        .await,
    )
    .await
    .unwrap();
    assert_eq!(changes(&w).await[0]["ci_status"], "failure");
}

#[tokio::test]
async fn untracked_repositories_unused_events_and_missing_releases_are_ignored_but_marked_processed(
) {
    let w = world().await;
    for (event, payload, why) in [
        (
            "pull_request",
            pr_payload("someone/else", "opened", 1, "x", false),
            "repository_not_tracked",
        ),
        ("ping", json!({ "zen": "hi" }), "event_not_used"),
        (
            "push",
            json!({ "repository": { "full_name": w.repo.clone() }, "ref": "refs/heads/main" }),
            "event_not_used",
        ),
        (
            "installation",
            json!({ "action": "created" }),
            "event_not_used",
        ),
    ] {
        let d = deliver(&w.pool, event, payload, true).await;
        assert_eq!(
            github::process_delivery(&w.pool, &d).await.unwrap(),
            Processed::Ignored(why),
            "{event}"
        );
        let done: bool = sqlx::query(
            "SELECT processed_at IS NOT NULL AS done FROM webhook_deliveries WHERE id = $1",
        )
        .bind(d.id)
        .fetch_one(&w.pool)
        .await
        .unwrap()
        .get("done");
        assert!(done);
    }
    // a tracked repo whose project has no open release
    sqlx::query("UPDATE releases SET status = 'cancelled' WHERE id = $1")
        .bind(w.release)
        .execute(&w.pool)
        .await
        .unwrap();
    let d = deliver(
        &w.pool,
        "pull_request",
        pr_payload(&w.repo, "opened", 3, "late", false),
        true,
    )
    .await;
    assert_eq!(
        github::process_delivery(&w.pool, &d).await.unwrap(),
        Processed::Ignored("no_open_release_or_change")
    );
}

#[tokio::test]
async fn unsigned_deliveries_are_never_claimed_and_tenants_stay_separate() {
    let pool = pool().await;
    let repo = format!("shared/repo-{}", tag());
    let a = world_for(&pool, &repo).await;
    let b = world_for(&pool, &repo).await; // a second organisation tracking the same repository
    let bad = deliver(
        &pool,
        "pull_request",
        pr_payload(&repo, "opened", 5, "forged", false),
        false,
    )
    .await;
    let good = deliver(
        &pool,
        "pull_request",
        pr_payload(&repo, "opened", 5, "real", false),
        true,
    )
    .await;
    let claimed = github::claim_deliveries(&pool, 5000).await.unwrap();
    assert!(
        claimed.iter().any(|d| d.id == good.id) && !claimed.iter().any(|d| d.id == bad.id),
        "a delivery with an invalid signature is never processed"
    );
    assert_eq!(
        github::process_delivery(&pool, &good).await.unwrap(),
        Processed::Linked(2)
    );
    for w in [&a, &b] {
        let rows = changes(w).await;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["commit_sha"], "real");
    }
    // another tenant cannot read this release's changes
    assert!(matches!(
        github::list_changes(&b.pool, b.scope, a.release).await,
        Err(RepoError::NotFound)
    ));
}

#[tokio::test]
async fn repository_mapping_is_validated_permissioned_and_tenant_scoped() {
    let w = world().await;
    for bad in ["no-slash", "a/b/c", "/x", "x/", "o w/n", ""] {
        assert!(
            matches!(
                github::set_repository(&w.pool, w.scope, &w.owner, w.project, Some(bad)).await,
                Err(RepoError::Validation(_))
            ),
            "{bad}"
        );
    }
    let viewer = Actor::User {
        id: Uuid::now_v7(),
        role: Role::Viewer,
    };
    assert!(matches!(
        github::set_repository(&w.pool, w.scope, &viewer, w.project, Some("a/b")).await,
        Err(RepoError::Forbidden("project:update"))
    ));
    let other = world().await;
    assert!(matches!(
        github::set_repository(
            &other.pool,
            other.scope,
            &other.owner,
            w.project,
            Some("a/b")
        )
        .await,
        Err(RepoError::NotFound)
    ));
    assert_eq!(
        github::repository_of(&w.pool, w.scope, w.project)
            .await
            .unwrap()
            .as_deref(),
        Some(w.repo.as_str())
    );
    assert!(
        github::set_repository(&w.pool, w.scope, &w.owner, w.project, None)
            .await
            .unwrap()
            .is_none(),
        "can be cleared"
    );
}

#[tokio::test]
async fn a_user_can_link_a_fetched_pull_request_with_files_and_checks() {
    let w = world().await;
    let pull = json!({ "number": 12, "title": "Add retry to capture", "state": "open", "merged": false, "html_url": "https://github.com/x/pull/12",
        "user": { "login": "Boredooms" }, "head": { "sha": "fetched-sha" }, "base": { "ref": "main" }, "additions": 40, "deletions": 5, "changed_files": 2 });
    let checks = vec![
        json!({ "id": 1, "name": "build", "status": "completed", "conclusion": "success", "html_url": "u" }),
    ];
    let out = github::link_pull(
        &w.pool,
        w.scope,
        &w.owner,
        w.release,
        github::PullInput {
            pull: pull.clone(),
            files: vec!["src/capture.rs".into(), "src/retry.rs".into()],
            checks,
            workflow_runs: vec![],
        },
    )
    .await
    .unwrap();
    assert_eq!(out["created"], true);
    assert_eq!(
        (
            out["change"]["ci_status"].clone(),
            out["change"]["changed_paths"].clone()
        ),
        (json!("success"), json!(["src/capture.rs", "src/retry.rs"]))
    );
    let again = github::link_pull(
        &w.pool,
        w.scope,
        &w.owner,
        w.release,
        github::PullInput {
            pull,
            files: vec![],
            checks: vec![],
            workflow_runs: vec![],
        },
    )
    .await
    .unwrap();
    assert_eq!(again["created"], false, "clicking twice does not duplicate");
    let viewer = Actor::User {
        id: Uuid::now_v7(),
        role: Role::Viewer,
    };
    assert!(matches!(
        github::link_pull(
            &w.pool,
            w.scope,
            &viewer,
            w.release,
            github::PullInput {
                pull: json!({}),
                files: vec![],
                checks: vec![],
                workflow_runs: vec![]
            }
        )
        .await,
        Err(RepoError::Forbidden("release:create"))
    ));
}
