//! Redis coordination against a real Redis (docker compose `redis` by default; TEST_REDIS_URL overrides).
use application::coordination::Coordination;
use std::time::Duration;
use uuid::Uuid;

async fn redis() -> Coordination {
    let url = std::env::var("TEST_REDIS_URL").unwrap_or_else(|_| "redis://localhost:6379".into());
    Coordination::connect(
        &url,
        &format!("test-{}", &Uuid::new_v4().simple().to_string()[..8]),
    )
    .await
    .expect("run `docker compose up -d`")
}

#[tokio::test]
async fn rate_limit_allows_up_to_the_limit_then_denies_with_a_retry_after() {
    let r = redis().await;
    for i in 1..=3u32 {
        let d = r.rate_limit("key-1", 3, 60).await.unwrap();
        assert!(d.allowed, "call {i}");
        assert_eq!(d.remaining, 3 - i);
    }
    let denied = r.rate_limit("key-1", 3, 60).await.unwrap();
    assert!(!denied.allowed);
    assert_eq!(denied.remaining, 0);
    assert!((1..=60).contains(&denied.retry_after_secs));
    // limits are per key
    assert!(r.rate_limit("key-2", 3, 60).await.unwrap().allowed);
}

#[tokio::test]
async fn a_lock_has_one_owner_and_only_the_owner_can_release_it() {
    let r = redis().await;
    assert!(r.try_lock("closer", "worker-a", 5_000).await.unwrap());
    assert!(
        !r.try_lock("closer", "worker-b", 5_000).await.unwrap(),
        "second owner must not acquire"
    );
    assert!(
        !r.unlock("closer", "worker-b").await.unwrap(),
        "a non-owner cannot release"
    );
    assert!(r.renew("closer", "worker-a", 5_000).await.unwrap());
    assert!(!r.renew("closer", "worker-b", 5_000).await.unwrap());
    assert!(r.unlock("closer", "worker-a").await.unwrap());
    assert!(
        r.try_lock("closer", "worker-b", 5_000).await.unwrap(),
        "free after release"
    );
}

#[tokio::test]
async fn a_lock_expires_so_a_crashed_leader_cannot_block_forever() {
    let r = redis().await;
    assert!(r.try_lock("leader", "crashed", 150).await.unwrap());
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(r.try_lock("leader", "next", 5_000).await.unwrap());
}

#[tokio::test]
async fn ping_and_invalid_urls() {
    redis().await.ping().await.unwrap();
    assert!(Coordination::connect("not a url", "x").await.is_err());
}

#[tokio::test]
#[ignore = "talks to the hosted Upstash Redis over TLS"]
async fn hosted_upstash_redis_answers_over_tls() {
    let _ = dotenvy::from_path("../../.env");
    let url = std::env::var("REDIS_URL").expect("REDIS_URL");
    assert!(url.starts_with("rediss://"), "hosted Redis must use TLS");
    let r = Coordination::connect(
        &url,
        &format!("it-{}", &Uuid::new_v4().simple().to_string()[..8]),
    )
    .await
    .unwrap();
    r.ping().await.unwrap();
    assert!(r.try_lock("it", "me", 2_000).await.unwrap());
    assert!(r.unlock("it", "me").await.unwrap());
    assert!(r.rate_limit("it", 5, 10).await.unwrap().allowed);
}
