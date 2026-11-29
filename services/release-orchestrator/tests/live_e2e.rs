//! End to end against the real services: Supabase PostgreSQL (hosted) and the real Flagsmith API.
//! Ignored by default. Run with:
//! `cargo test -p release-orchestrator --test live_e2e -- --ignored --nocapture`
//! It writes demo rows to the hosted database and temporarily changes the Development segment split
//! (restored at the end).
use domain::{Command, OrganizationScope, Role};
use integrations::flagsmith::{FlagsmithClient, FlagsmithConfig};
use persistence::audit::Actor;
use persistence::releases::{apply_command, create_release, get_release, NewRelease};
use persistence::{identity, projects};
use release_orchestrator::Orchestrator;
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use std::time::Duration;
use uuid::Uuid;

#[tokio::test]
#[ignore = "uses hosted Supabase and the real Flagsmith API"]
async fn live_release_flows_from_draft_to_a_verified_flagsmith_stage() {
    let _ = dotenvy::from_path("../../.env");
    let db = std::env::var("DATABASE_URL").expect("DATABASE_URL");
    let pool = PgPoolOptions::new()
        .max_connections(3)
        .connect_with({
            use sqlx::postgres::PgConnectOptions;
            use std::str::FromStr;
            PgConnectOptions::from_str(&db)
                .unwrap()
                .statement_cache_capacity(0)
        })
        .await
        .expect("connect hosted database");
    let flagsmith = Arc::new(
        FlagsmithClient::new(FlagsmithConfig {
            api_url: std::env::var("FLAGSMITH_API_URL")
                .unwrap_or_else(|_| "https://api.flagsmith.com".into()),
            organisation_key: std::env::var("FLAGSMITH_ORGANIZATION_TOKEN")
                .expect("FLAGSMITH_ORGANIZATION_TOKEN"),
            timeout: Duration::from_secs(20),
        })
        .unwrap(),
    );

    let tag = &Uuid::new_v4().simple().to_string()[..8];
    let uid = identity::upsert_user(
        &pool,
        &format!("user_live_e2e_{tag}"),
        "release.manager@payflow.example",
        Some("Maya Chen"),
    )
    .await
    .unwrap()
    .id;
    let org = identity::create_organization(&pool, uid, "PayFlow", &format!("payflow-{tag}"))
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
        &format!("proj-{tag}"),
        Some("payflow/payments"),
    )
    .await
    .unwrap();
    let project_id: Uuid = project["id"].as_str().unwrap().parse().unwrap();
    // Connect Flagsmith the way the API does: sealed credential in `integrations`, project settings filled in.
    let real_token =
        std::env::var("FLAGSMITH_ORGANIZATION_TOKEN").expect("FLAGSMITH_ORGANIZATION_TOKEN");
    let secrets = integrations::secrets::SecretBox::from_base64(
        &std::env::var("ENCRYPTION_KEY").expect("ENCRYPTION_KEY"),
        1,
    )
    .unwrap();
    let integration_id = Uuid::now_v7();
    let sealed = secrets.seal(integration_id, &real_token).unwrap();
    persistence::integrations::save_verified(
        &pool,
        scope,
        &owner,
        persistence::integrations::SaveConnection {
            id: integration_id,
            provider: "flagsmith",
            project_id: Some(project_id),
            external_project_id: Some("57058".into()),
            external_environment: Some("Development".into()),
            ciphertext: sealed.ciphertext,
            nonce: sealed.nonce,
            key_version: sealed.key_version,
            credential_prefix: integrations::secrets::display_suffix(&real_token),
            metadata: serde_json::json!({}),
        },
        chrono::Utc::now(),
    )
    .await
    .unwrap();

    // Ladder starts at 5 so the real segment actually changes from its resting value of 1.
    let mut n = NewRelease::with_defaults(project_id, "Payment Engine V2", "production");
    n.ladder = vec![5, 100];
    n.flags = vec![(
        "release_payment_v2".into(),
        Some("payment_v2_canary".into()),
    )];
    let rel = create_release(&pool, scope, &owner, n).await.unwrap();
    let id: Uuid = rel["id"].as_str().unwrap().parse().unwrap();

    let decoy = Arc::new(
        FlagsmithClient::new(FlagsmithConfig {
            api_url: "https://api.flagsmith.com".into(),
            organisation_key: "decoy-key-that-flagsmith-rejects".into(),
            timeout: Duration::from_secs(20),
        })
        .unwrap(),
    );
    let resolver = Arc::new(release_orchestrator::StoredCredentials {
        pool: pool.clone(),
        secrets,
        api_url: "https://api.flagsmith.com".into(),
    });
    let orch =
        Orchestrator::new(pool.clone(), decoy, format!("live-e2e-{tag}")).with_resolver(resolver);
    apply_command(&pool, scope, id, Command::Analyze, &owner, None)
        .await
        .unwrap();
    apply_command_and_drain(&orch).await;
    assert_eq!(
        get_release(&pool, scope, id).await.unwrap()["status"],
        "ready"
    );

    apply_command(&pool, scope, id, Command::Start, &owner, None)
        .await
        .unwrap();
    apply_command_and_drain(&orch).await;

    let r = get_release(&pool, scope, id).await.unwrap();
    println!(
        "release after start: status={} verified_exposure={} stage1={}",
        r["status"], r["current_percentage"], r["stages"][0]["status"]
    );
    assert_eq!(
        (
            r["status"].as_str(),
            r["current_percentage"].as_i64(),
            r["stages"][0]["status"].as_str()
        ),
        (Some("running"), Some(5), Some("active"))
    );

    // Independent confirmation straight from Flagsmith.
    let seg = flagsmith.read_segment(57058, 1_209_866).await.unwrap();
    println!(
        "flagsmith segment payment_v2_canary split = {:?}",
        seg.percentage
    );
    assert_eq!(seg.percentage, Some(5));

    // Restore the shared Development segment to its resting value.
    let back = flagsmith
        .set_segment_percentage(57058, 1_209_866, 1)
        .await
        .unwrap();
    assert_eq!(back.observed, 1);
}

async fn apply_command_and_drain(orch: &Orchestrator<FlagsmithClient>) {
    for _ in 0..8 {
        let t = orch.run_once().await.unwrap();
        if t.claimed == 0 {
            break;
        }
    }
}
