//! Live checks against the real Flagsmith project. Ignored by default; run explicitly:
//! `cargo test -p releasemind-integrations --test live_flagsmith -- --ignored --nocapture`
//! Requires FLAGSMITH_ORGANIZATION_TOKEN (read from the repository .env).
use integrations::flagsmith::{FlagsmithClient, FlagsmithConfig};
use std::time::Duration;

const PROJECT: i64 = 57058;
const SEGMENT: i64 = 1209866; // payment_v2_canary

fn live() -> FlagsmithClient {
    dotenvy::from_path("../../.env").expect("load .env");
    let key = std::env::var("FLAGSMITH_ORGANIZATION_TOKEN").expect("FLAGSMITH_ORGANIZATION_TOKEN");
    let url =
        std::env::var("FLAGSMITH_API_URL").unwrap_or_else(|_| "https://api.flagsmith.com".into());
    FlagsmithClient::new(FlagsmithConfig {
        api_url: url,
        organisation_key: key,
        timeout: Duration::from_secs(20),
    })
    .unwrap()
}

#[tokio::test]
#[ignore = "talks to the real Flagsmith API"]
async fn live_inventory_reads() {
    let c = live();
    let projects = c.list_projects().await.unwrap();
    assert!(projects.iter().any(|p| p.id == PROJECT), "{projects:?}");
    let envs = c.list_environments(PROJECT).await.unwrap();
    assert!(envs.iter().any(|e| e.name == "Development"));
    let feats = c.list_features(PROJECT).await.unwrap();
    assert!(
        feats.iter().any(|f| f.name == "release_payment_v2"),
        "{feats:?}"
    );
    let segs = c.list_segments(PROJECT).await.unwrap();
    assert!(segs.iter().any(|s| s.name == "payment_v2_canary"));
}

#[tokio::test]
#[ignore = "writes to the real Flagsmith API (Development environment segment), then restores it"]
async fn live_percentage_write_is_verified_and_restored() {
    let c = live();
    let start = c
        .read_segment(PROJECT, SEGMENT)
        .await
        .unwrap()
        .percentage
        .expect("one split");
    let target = if start == 5 { 10 } else { 5 };
    let out = c
        .set_segment_percentage(PROJECT, SEGMENT, target)
        .await
        .unwrap();
    assert_eq!(
        (out.observed, out.verified, out.no_op),
        (target, true, false)
    );
    // independent read-back
    assert_eq!(
        c.read_segment(PROJECT, SEGMENT).await.unwrap().percentage,
        Some(target)
    );
    // restore and verify
    let back = c
        .set_segment_percentage(PROJECT, SEGMENT, start)
        .await
        .unwrap();
    assert_eq!(back.observed, start);
    println!("live write verified: {start} -> {target} -> {start}");
}
