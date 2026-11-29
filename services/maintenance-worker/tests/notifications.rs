//! Approval notifications against real PostgreSQL, with a local HTTP double standing in for Resend (test-only).
use chrono::Utc;
use domain::policy::PolicySnapshot;
use domain::{Command, OrganizationScope, Role};
use integrations::resend::{ResendClient, ResendConfig};
use maintenance_worker::Notifier;
use persistence::audit::Actor;
use persistence::releases::{apply_command, create_release, NewRelease};
use persistence::{approvals, identity, notifications, projects};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{PgPool, Row};
use std::str::FromStr;
use std::time::Duration;
use uuid::Uuid;
use wiremock::matchers::{method, path, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn tag() -> String {
    Uuid::new_v4().simple().to_string()[..10].to_string()
}
/// Own database so notification events from other suites are never claimed here.
async fn pool() -> PgPool {
    let url = std::env::var("TEST_DATABASE_URL")
        .unwrap_or_else(|_| "postgres://releasemind:releasemind@localhost:5432/releasemind".into());
    let base = PgConnectOptions::from_str(&url).unwrap();
    let admin = PgPoolOptions::new()
        .max_connections(1)
        .connect_with(base.clone())
        .await
        .expect("run `docker compose up -d`");
    let _ = sqlx::query("CREATE DATABASE rm_notifications_test")
        .execute(&admin)
        .await;
    let pool = PgPoolOptions::new()
        .max_connections(4)
        .connect_with(base.database("rm_notifications_test"))
        .await
        .unwrap();
    persistence::MIGRATOR.run(&pool).await.unwrap();
    // Leftovers from an interrupted run must not be claimed by this one.
    sqlx::query("UPDATE outbox_events SET dispatched_at = now() WHERE dispatched_at IS NULL")
        .execute(&pool)
        .await
        .unwrap();
    pool
}
fn notifier(url: &str) -> Notifier {
    Notifier {
        mail: Some(
            ResendClient::new(ResendConfig {
                api_url: url.into(),
                api_key: "re_test".into(),
                from: "ReleaseMind <n@example.test>".into(),
                timeout: Duration::from_secs(5),
            })
            .unwrap(),
        ),
        app_base_url: "https://app.example.test".into(),
    }
}

struct Fixture {
    pool: PgPool,
    scope: OrganizationScope,
    approval: Uuid,
}

/// Owner requests (so is excluded), one approver member, and one extra recipient configured on the org.
async fn fixture() -> Fixture {
    let pool = pool().await;
    let uid = identity::upsert_user(
        &pool,
        &format!("user_{}", tag()),
        "owner@example.test",
        None,
    )
    .await
    .unwrap()
    .id;
    let m = identity::create_organization(&pool, uid, "PayFlow", &format!("payflow-{}", tag()))
        .await
        .unwrap();
    let scope = OrganizationScope::new(m.organization_id);
    let owner = Actor::User {
        id: uid,
        role: Role::Owner,
    };
    let approver = identity::upsert_user(
        &pool,
        &format!("user_{}", tag()),
        "approver@example.test",
        Some("Approver"),
    )
    .await
    .unwrap()
    .id;
    sqlx::query(
        "INSERT INTO memberships (id, organization_id, user_id, role) VALUES ($1,$2,$3,'approver')",
    )
    .bind(Uuid::now_v7())
    .bind(scope.id())
    .bind(approver)
    .execute(&pool)
    .await
    .unwrap();
    let viewer = identity::upsert_user(
        &pool,
        &format!("user_{}", tag()),
        "viewer@example.test",
        None,
    )
    .await
    .unwrap()
    .id;
    sqlx::query(
        "INSERT INTO memberships (id, organization_id, user_id, role) VALUES ($1,$2,$3,'viewer')",
    )
    .bind(Uuid::now_v7())
    .bind(scope.id())
    .bind(viewer)
    .execute(&pool)
    .await
    .unwrap();
    identity::update_organization(
        &pool,
        scope,
        &owner,
        None,
        None,
        Some(&["oncall@example.test".to_string()]),
    )
    .await
    .unwrap();
    let p = projects::create_project(
        &pool,
        scope,
        &owner,
        "proj_payflow",
        &format!("proj-{}", tag()),
        None,
    )
    .await
    .unwrap();
    let project_id: Uuid = p["id"].as_str().unwrap().parse().unwrap();
    let mut n = NewRelease::with_defaults(project_id, "Payment Engine V2", "production");
    n.flags = vec![(
        "release_payment_v2".into(),
        Some("payment_v2_canary".into()),
    )];
    n.policy = PolicySnapshot::default();
    let rel = create_release(&pool, scope, &owner, n).await.unwrap();
    let id: Uuid = rel["id"].as_str().unwrap().parse().unwrap();
    let sys = Actor::System {
        label: "orchestrator",
    };
    apply_command(&pool, scope, id, Command::Analyze, &owner, None)
        .await
        .unwrap();
    apply_command(&pool, scope, id, Command::AnalysisComplete, &sys, None)
        .await
        .unwrap();
    apply_command(&pool, scope, id, Command::Start, &owner, None)
        .await
        .unwrap();
    let stage: Uuid =
        sqlx::query("SELECT id FROM rollout_stages WHERE release_id = $1 AND position = 1")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap()
            .get("id");
    sqlx::query("UPDATE rollout_stages SET status = 'active', window_started_at = now() - interval '10 minutes', window_closes_at = now() - interval '5 minutes' WHERE id = $1").bind(stage).execute(&pool).await.unwrap();
    sqlx::query("UPDATE releases SET current_percentage = 1 WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO release_decisions (id, organization_id, release_id, stage_id, window_start, window_end, result, checks, sample_count, sufficient, policy_snapshot_hash, telemetry_source, evaluator_version, inputs_hash) \
         VALUES ($1,$2,$3,$4, now() - interval '10 minutes', now() - interval '5 minutes', 'pass', '[]'::jsonb, 1000, true, 'sha256:t', 'application', '1.0.0', $5)")
        .bind(Uuid::now_v7()).bind(scope.id()).bind(id).bind(stage).bind(tag()).execute(&pool).await.unwrap();
    // Drain the outbox rows created while setting up, so only the approval event is left to claim.
    sqlx::query("UPDATE outbox_events SET dispatched_at = now() WHERE dispatched_at IS NULL")
        .execute(&pool)
        .await
        .unwrap();
    let a = approvals::request_stage_approval(&pool, scope, id, Utc::now())
        .await
        .unwrap();
    Fixture {
        pool,
        scope,
        approval: a["approval_id"].as_str().unwrap().parse().unwrap(),
    }
}

async fn attempts(f: &Fixture) -> Vec<serde_json::Value> {
    notifications::list_for_approval(&f.pool, f.scope, f.approval)
        .await
        .unwrap()
}

#[tokio::test]
async fn emails_eligible_approvers_and_extras_once_and_tracks_delivery() {
    let _g = SERIAL.lock().await;
    let f = fixture().await;
    let s = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/emails"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({ "id": "em-1" })))
        .mount(&s)
        .await;
    Mock::given(method("GET"))
        .and(path_regex("^/emails/em-1$"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(serde_json::json!({ "id": "em-1", "last_event": "delivered" })),
        )
        .mount(&s)
        .await;
    let n = notifier(&s.uri());
    let r = n.run_once(&f.pool, "w1").await.unwrap();
    assert_eq!(
        (r.sent, r.failed),
        (2, 0),
        "approver + extra; owner is the requester and self-approval is off; viewer cannot approve"
    );
    let posts: Vec<serde_json::Value> = s
        .received_requests()
        .await
        .unwrap()
        .iter()
        .filter(|q| q.method.as_str() == "POST")
        .map(|q| serde_json::from_slice(&q.body).unwrap())
        .collect();
    let mut to: Vec<String> = posts
        .iter()
        .map(|p| p["to"][0].as_str().unwrap().to_string())
        .collect();
    to.sort();
    assert_eq!(to, ["approver@example.test", "oncall@example.test"]);
    assert!(posts[0]["subject"].as_str().unwrap().contains("1% → 5%"));
    assert!(posts[0]["text"].as_str().unwrap().contains(&format!(
        "https://app.example.test/app/approvals/{}",
        f.approval
    )));
    let rows = attempts(&f).await;
    assert_eq!(rows.len(), 2);
    assert!(
        rows.iter()
            .all(|x| x["status"] == "sent" && x["delivery_status"] == "delivered"),
        "{rows:?}"
    );
    assert!(rows.iter().all(|x| x["recipient_hint"]
        .as_str()
        .unwrap()
        .contains("•••@example.test")));
    let stored: i64 = sqlx::query("SELECT count(*) AS c FROM notification_attempts WHERE approval_id = $1 AND recipient_hash LIKE '%@%'").bind(f.approval).fetch_one(&f.pool).await.unwrap().get("c");
    assert_eq!(stored, 0, "plain addresses are never stored");
    // Redelivery of the same event sends nothing new.
    sqlx::query("INSERT INTO outbox_events (id, event_type, aggregate_type, aggregate_id, organization_id, payload, correlation_id) VALUES ($1,'approval.requested','approval',$2,$3,$4,$5)")
        .bind(Uuid::now_v7()).bind(f.approval).bind(f.scope.id()).bind(serde_json::json!({ "approval_id": f.approval })).bind(Uuid::now_v7()).execute(&f.pool).await.unwrap();
    let again = n.run_once(&f.pool, "w1").await.unwrap();
    assert_eq!((again.sent, again.skipped), (0, 2));
}

#[tokio::test]
async fn provider_outage_keeps_the_event_for_retry_and_rejection_does_not() {
    let _g = SERIAL.lock().await;
    let f = fixture().await;
    let s = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/emails"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&s)
        .await;
    let r = notifier(&s.uri()).run_once(&f.pool, "w2").await.unwrap();
    assert_eq!((r.sent, r.failed), (0, 2));
    let pending: i64 = sqlx::query("SELECT count(*) AS c FROM outbox_events WHERE aggregate_id = $1 AND event_type = 'approval.requested' AND dispatched_at IS NULL AND last_error LIKE 'unavailable%'")
        .bind(f.approval).fetch_one(&f.pool).await.unwrap().get("c");
    assert_eq!(
        pending, 1,
        "a 503 is retried later through the outbox backoff"
    );
    assert!(attempts(&f).await.iter().all(|x| x["status"] == "failed"));

    let g = fixture().await;
    let s2 = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/emails"))
        .respond_with(
            ResponseTemplate::new(422)
                .set_body_json(serde_json::json!({ "message": "invalid from" })),
        )
        .mount(&s2)
        .await;
    let r = notifier(&s2.uri()).run_once(&g.pool, "w3").await.unwrap();
    assert!(r.failed >= 2);
    let left: i64 = sqlx::query(
        "SELECT count(*) AS c FROM outbox_events WHERE aggregate_id = $1 AND dispatched_at IS NULL",
    )
    .bind(g.approval)
    .fetch_one(&g.pool)
    .await
    .unwrap()
    .get("c");
    assert_eq!(
        left, 0,
        "a rejected message is recorded and not retried forever"
    );
    assert!(attempts(&g).await.iter().any(|x| x["error"]
        .as_str()
        .unwrap_or_default()
        .starts_with("rejected")));
}

#[tokio::test]
async fn missing_email_config_is_recorded_not_faked() {
    let _g = SERIAL.lock().await;
    let f = fixture().await;
    let n = Notifier {
        mail: None,
        app_base_url: "http://localhost:5173".into(),
    };
    let r = n.run_once(&f.pool, "w4").await.unwrap();
    assert_eq!((r.sent, r.failed), (0, 2));
    assert!(attempts(&f).await.iter().all(|x| x["status"] == "failed"
        && x["error"]
            .as_str()
            .unwrap()
            .starts_with("email.not_configured")));
}

#[tokio::test]
async fn the_orchestrator_claim_excludes_notification_events() {
    let _g = SERIAL.lock().await;
    let f = fixture().await;
    let claimed = notifications::claim_filtered(
        &f.pool,
        "orch",
        50,
        30,
        None,
        Some(notifications::NOTIFICATION_EVENTS),
    )
    .await
    .unwrap();
    assert!(claimed.iter().all(|c| c.event_type != "approval.requested"));
    let mine = notifications::claim_filtered(
        &f.pool,
        "notifier",
        50,
        30,
        Some(notifications::NOTIFICATION_EVENTS),
        None,
    )
    .await
    .unwrap();
    assert!(mine.iter().any(|c| c.aggregate_id == f.approval));
}
