//! Contract tests against recorded response shapes (fixtures captured from the live API on 2026-11-29).
use integrations::flagsmith::{FlagProvider, FlagsmithClient, FlagsmithConfig, ProviderError};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

const SEGMENT: &str = include_str!("fixtures/segment.json");
const KEY: &str = "org-key-for-tests";

fn client(server: &MockServer, timeout_ms: u64) -> FlagsmithClient {
    FlagsmithClient::new(FlagsmithConfig {
        api_url: server.uri(),
        organisation_key: KEY.into(),
        timeout: Duration::from_millis(timeout_ms),
    })
    .unwrap()
}

fn segment_with(value: &str) -> Value {
    let mut v: Value = serde_json::from_str(SEGMENT).unwrap();
    v["rules"][0]["rules"][0]["conditions"][0]["value"] = json!(value);
    v
}

const SEG_PATH: &str = "/api/v1/projects/57058/segments/1209866/";

/// Stateful fake of the segment endpoint: GET returns the stored tree, PATCH replaces `rules`.
struct SegmentState {
    stored: Arc<Mutex<Value>>,
    patches: Arc<Mutex<Vec<Value>>>,
    /// When true the provider accepts the PATCH but does not persist it.
    ignore_writes: bool,
}

impl Respond for SegmentState {
    fn respond(&self, req: &Request) -> ResponseTemplate {
        if req.method.as_str() == "PATCH" {
            let body: Value = serde_json::from_slice(&req.body).unwrap();
            self.patches.lock().unwrap().push(body.clone());
            if !self.ignore_writes {
                self.stored.lock().unwrap()["rules"] = body["rules"].clone();
            }
        }
        ResponseTemplate::new(200).set_body_json(self.stored.lock().unwrap().clone())
    }
}

async fn mount_segment(
    server: &MockServer,
    initial: &str,
    ignore_writes: bool,
) -> (Arc<Mutex<Value>>, Arc<Mutex<Vec<Value>>>) {
    let stored = Arc::new(Mutex::new(segment_with(initial)));
    let patches = Arc::new(Mutex::new(vec![]));
    Mock::given(path(SEG_PATH))
        .respond_with(SegmentState {
            stored: stored.clone(),
            patches: patches.clone(),
            ignore_writes,
        })
        .mount(server)
        .await;
    (stored, patches)
}

#[tokio::test]
async fn sends_api_key_header_and_parses_segment() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(SEG_PATH))
        .and(header("authorization", format!("Api-Key {KEY}").as_str()))
        .respond_with(ResponseTemplate::new(200).set_body_json(segment_with("1")))
        .expect(1)
        .mount(&server)
        .await;
    let seg = client(&server, 2000)
        .read_segment(57058, 1209866)
        .await
        .unwrap();
    assert_eq!(
        (seg.name.as_str(), seg.percentage),
        ("payment_v2_canary", Some(1))
    );
}

#[tokio::test]
async fn set_percentage_replaces_only_the_split_and_verifies_by_reading_back() {
    let server = MockServer::start().await;
    let (stored, patches) = mount_segment(&server, "1", false).await;
    let out = client(&server, 2000)
        .set_segment_percentage(57058, 1209866, 5)
        .await
        .unwrap();
    assert_eq!(
        (out.desired, out.observed, out.no_op, out.verified),
        (5, 5, false, true)
    );

    let sent = patches.lock().unwrap();
    assert_eq!(sent.len(), 1);
    let conds = &sent[0]["rules"][0]["rules"][0]["conditions"];
    // the split changed ...
    assert_eq!(conds[0]["value"], "5");
    // ... ids are preserved so the provider updates in place ...
    assert_eq!(conds[0]["id"], 84333350);
    assert_eq!(sent[0]["rules"][0]["id"], 4350433);
    // ... and the unrelated targeting condition added by someone else is untouched.
    assert_eq!(conds[1]["operator"], "EQUAL");
    assert_eq!(conds[1]["value"], "IN");
    assert_eq!(
        stored.lock().unwrap()["rules"][0]["rules"][0]["conditions"][0]["value"],
        "5"
    );
    // only `rules` is sent, never the whole segment object
    assert_eq!(
        sent[0].as_object().unwrap().keys().collect::<Vec<_>>(),
        ["rules"]
    );
}

#[tokio::test]
async fn already_at_desired_value_sends_no_write() {
    let server = MockServer::start().await;
    let (_, patches) = mount_segment(&server, "10", false).await;
    let out = client(&server, 2000)
        .set_segment_percentage(57058, 1209866, 10)
        .await
        .unwrap();
    assert!(out.no_op && out.verified);
    assert!(patches.lock().unwrap().is_empty());
}

#[tokio::test]
async fn accepted_write_that_did_not_stick_is_a_verification_mismatch() {
    let server = MockServer::start().await;
    mount_segment(&server, "1", true).await;
    let err = client(&server, 2000)
        .set_segment_percentage(57058, 1209866, 25)
        .await
        .unwrap_err();
    assert_eq!(
        err,
        ProviderError::VerificationMismatch {
            desired: 25,
            observed: Some(1)
        }
    );
}

#[tokio::test]
async fn refuses_segments_without_exactly_one_split() {
    let server = MockServer::start().await;
    let mut none = segment_with("1");
    none["rules"][0]["rules"][0]["conditions"]
        .as_array_mut()
        .unwrap()
        .remove(0);
    Mock::given(method("GET"))
        .and(path(SEG_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_json(none))
        .mount(&server)
        .await;
    let err = client(&server, 2000)
        .set_segment_percentage(57058, 1209866, 5)
        .await
        .unwrap_err();
    assert!(matches!(err, ProviderError::InvalidResponse(_)));
}

#[tokio::test]
async fn out_of_range_percentage_is_rejected_before_any_call() {
    let server = MockServer::start().await; // no mocks: any request would 404
    assert!(matches!(
        client(&server, 500).set_segment_percentage(1, 1, 101).await,
        Err(ProviderError::InvalidResponse(_))
    ));
}

async fn status_maps_to(status: u16, retry_after: Option<&str>) -> ProviderError {
    let server = MockServer::start().await;
    let mut r = ResponseTemplate::new(status);
    if let Some(v) = retry_after {
        r = r.insert_header("retry-after", v);
    }
    Mock::given(path(SEG_PATH))
        .respond_with(r)
        .mount(&server)
        .await;
    client(&server, 2000)
        .read_segment(57058, 1209866)
        .await
        .unwrap_err()
}

#[tokio::test]
async fn http_failures_map_to_documented_classes() {
    assert_eq!(status_maps_to(401, None).await, ProviderError::Unauthorized);
    assert_eq!(status_maps_to(403, None).await, ProviderError::Unauthorized);
    assert_eq!(status_maps_to(404, None).await, ProviderError::NotFound);
    assert_eq!(status_maps_to(409, None).await, ProviderError::Conflict);
    assert_eq!(
        status_maps_to(429, Some("7")).await,
        ProviderError::RateLimited {
            retry_after: Some(Duration::from_secs(7))
        }
    );
    assert_eq!(
        status_maps_to(503, None).await,
        ProviderError::Unavailable(503)
    );
    assert!(status_maps_to(503, None).await.is_retryable());
    assert!(!status_maps_to(401, None).await.is_retryable());
    assert!(matches!(
        status_maps_to(400, None).await,
        ProviderError::InvalidResponse(_)
    ));
}

#[tokio::test]
async fn a_slow_provider_is_a_timeout_not_a_failure() {
    let server = MockServer::start().await;
    Mock::given(path(SEG_PATH))
        .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_millis(600)))
        .mount(&server)
        .await;
    assert_eq!(
        client(&server, 100)
            .read_segment(57058, 1209866)
            .await
            .unwrap_err(),
        ProviderError::Timeout
    );
    assert!(
        !ProviderError::Timeout.is_retryable(),
        "a timeout must be reconciled by a read, never blindly retried"
    );
}

#[tokio::test]
async fn unexpected_shapes_name_the_problem() {
    let server = MockServer::start().await;
    Mock::given(path(SEG_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "id": 1 })))
        .mount(&server)
        .await;
    assert!(matches!(
        client(&server, 2000).read_segment(57058, 1209866).await,
        Err(ProviderError::InvalidResponse(_))
    ));
}

#[tokio::test]
async fn lists_accept_paged_objects_and_bare_arrays() {
    let server = MockServer::start().await;
    Mock::given(path("/api/v1/projects/"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(
                json!([{ "id": 57058, "name": "ReleaseMind", "organisation": 42686 }]),
            ),
        )
        .mount(&server)
        .await;
    Mock::given(path("/api/v1/environments/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "count": 2, "next": null, "previous": null, "results": [
            { "id": 122057, "name": "Development", "api_key": "dev_key", "project": 57058, "uuid": "x" },
            { "id": 122058, "name": "Production", "api_key": "prod_key", "project": 57058, "uuid": "y" } ] })))
        .mount(&server)
        .await;
    let c = client(&server, 2000);
    assert_eq!(c.list_projects().await.unwrap()[0].name, "ReleaseMind");
    let envs = c.list_environments(57058).await.unwrap();
    assert_eq!(
        envs.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(),
        ["Development", "Production"]
    );
}

#[tokio::test]
async fn trait_object_forwards_to_the_real_client() {
    let server = MockServer::start().await;
    mount_segment(&server, "1", false).await;
    let provider: Box<dyn FlagProvider> = Box::new(client(&server, 2000));
    assert_eq!(
        provider
            .set_segment_percentage(57058, 1209866, 5)
            .await
            .unwrap()
            .observed,
        5
    );
    assert_eq!(
        provider
            .read_segment(57058, 1209866)
            .await
            .unwrap()
            .percentage,
        Some(5)
    );
}

#[test]
fn debug_output_never_contains_the_key() {
    let cfg = FlagsmithConfig {
        api_url: "https://x".into(),
        organisation_key: KEY.into(),
        timeout: Duration::from_secs(1),
    };
    assert!(!format!("{cfg:?}").contains(KEY));
    assert!(!format!("{:?}", FlagsmithClient::new(cfg).unwrap()).contains(KEY));
}
