//! Provisioning contract tests: a small stateful stand-in for the Flagsmith endpoints (shapes recorded from the
//! live API on 2026-11-29) plus an ignored run against the real project.
use integrations::flagsmith::{Environment, FlagsmithClient, FlagsmithConfig, ProviderError};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

#[derive(Default)]
struct State {
    features: Vec<Value>,
    segments: Vec<Value>,
    fsegs: Vec<Value>,
    states: Vec<Value>,
    calls: Vec<String>,
    /// when true, an override is accepted but never becomes enabled (provider ignored it)
    drop_overrides: bool,
}

struct Fake(Arc<Mutex<State>>);

impl Respond for Fake {
    fn respond(&self, req: &Request) -> ResponseTemplate {
        let mut s = self.0.lock().unwrap();
        let path = req.url.path().to_string();
        let query = req.url.query().unwrap_or("").to_string();
        let m = req.method.as_str().to_string();
        s.calls.push(format!("{m} {path}"));
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let paged = |v: &Vec<Value>| {
            ResponseTemplate::new(200).set_body_json(
                json!({ "count": v.len(), "next": null, "previous": null, "results": v }),
            )
        };
        match (m.as_str(), path.as_str()) {
            ("GET", "/api/v1/projects/57058/features/") => paged(&s.features),
            ("POST", "/api/v1/projects/57058/features/") => {
                let f = json!({ "id": 1, "name": body["name"], "default_enabled": false });
                s.features.push(f.clone());
                ResponseTemplate::new(201).set_body_json(f)
            }
            ("GET", "/api/v1/projects/57058/segments/") => paged(&s.segments),
            ("POST", "/api/v1/projects/57058/segments/") => {
                let seg = json!({ "id": 2, "name": body["name"], "project": 57058, "rules": body["rules"] });
                s.segments.push(seg.clone());
                ResponseTemplate::new(201).set_body_json(seg)
            }
            ("GET", "/api/v1/projects/57058/segments/2/") => {
                ResponseTemplate::new(200).set_body_json(s.segments[0].clone())
            }
            ("GET", "/api/v1/features/feature-segments/") => {
                let _ = query;
                paged(&s.fsegs)
            }
            ("POST", "/api/v1/features/feature-segments/") => {
                let f = json!({ "id": 3, "feature": 1, "segment": body["segment"], "environment": body["environment"], "priority": 0 });
                s.fsegs.push(f.clone());
                ResponseTemplate::new(201).set_body_json(f)
            }
            ("GET", "/api/v1/features/featurestates/") => paged(&s.states),
            ("POST", "/api/v1/features/featurestates/") => {
                if !s.drop_overrides {
                    s.states.push(json!({ "id": 9, "feature": 1, "environment": 10, "enabled": true, "feature_segment": body["feature_segment"] }));
                }
                ResponseTemplate::new(201).set_body_json(json!({ "id": 9 }))
            }
            ("POST", p) if p.ends_with("/versions/") => ResponseTemplate::new(201)
                .set_body_json(json!({ "uuid": "v-uuid", "published": false })),
            ("POST", p) if p.ends_with("/featurestates/") && p.contains("/versions/") => {
                if !s.drop_overrides {
                    s.fsegs.push(json!({ "id": 4, "feature": 1, "segment": 2, "environment": 10, "priority": 0 }));
                    s.states.push(json!({ "id": 10, "feature": 1, "environment": 10, "enabled": true, "feature_segment": 4 }));
                }
                ResponseTemplate::new(201).set_body_json(
                    json!({ "id": 10, "feature_segment": { "id": 4, "segment": 2 } }),
                )
            }
            ("POST", p) if p.ends_with("/publish/") => ResponseTemplate::new(200)
                .set_body_json(json!({ "live_from": "2026-11-29T00:00:00Z" })),
            _ => ResponseTemplate::new(404),
        }
    }
}

fn env(v2: bool) -> Environment {
    Environment {
        id: 10,
        name: "Development".into(),
        api_key: "dev".into(),
        project: 57058,
        use_v2_feature_versioning: v2,
    }
}

async fn setup(state: State) -> (MockServer, FlagsmithClient, Arc<Mutex<State>>) {
    let server = MockServer::start().await;
    let shared = Arc::new(Mutex::new(state));
    Mock::given(any())
        .respond_with(Fake(shared.clone()))
        .mount(&server)
        .await;
    let c = FlagsmithClient::new(FlagsmithConfig {
        api_url: server.uri(),
        organisation_key: "k".into(),
        timeout: Duration::from_secs(2),
    })
    .unwrap();
    (server, c, shared)
}

fn split_segment(pct: &str) -> Value {
    json!({ "id": 2, "name": "payment_v2_canary", "project": 57058, "rules": [{ "id": 1, "type": "ALL", "rules": [{ "id": 2, "type": "ANY", "conditions": [{ "id": 3, "operator": "PERCENTAGE_SPLIT", "property": null, "value": pct }] }], "conditions": [] }] })
}

#[tokio::test]
async fn v2_environment_creates_feature_segment_and_override_through_versions_then_reads_back() {
    let (_s, c, st) = setup(State::default()).await;
    let r = c
        .provision(
            57058,
            &env(true),
            "release_payment_v2",
            "payment_v2_canary",
            1,
        )
        .await
        .unwrap();
    assert!(r.feature_created && r.segment_created && r.override_created && r.override_enabled);
    let calls = st.lock().unwrap().calls.clone();
    let pos = |needle: &str| {
        calls
            .iter()
            .position(|c| c.ends_with(needle))
            .unwrap_or_else(|| panic!("missing {needle} in {calls:?}"))
    };
    assert!(
        pos("/versions/") < pos("/versions/v-uuid/featurestates/")
            && pos("/versions/v-uuid/featurestates/") < pos("/versions/v-uuid/publish/"),
        "{calls:?}"
    );
    assert!(
        !calls
            .iter()
            .any(|c| c == "POST /api/v1/features/featurestates/"),
        "v2 environments must not use the direct featurestate write"
    );
    assert!(
        !calls
            .iter()
            .any(|c| c == "POST /api/v1/features/feature-segments/"),
        "the nested feature_segment avoids an orphan"
    );
}

#[tokio::test]
async fn v1_environment_uses_feature_segments_and_direct_featurestates() {
    let (_s, c, st) = setup(State::default()).await;
    let r = c
        .provision(
            57058,
            &env(false),
            "release_payment_v2",
            "payment_v2_canary",
            1,
        )
        .await
        .unwrap();
    assert!(r.override_created && r.override_enabled);
    let calls = st.lock().unwrap().calls.clone();
    assert!(
        calls
            .iter()
            .any(|c| c == "POST /api/v1/features/feature-segments/")
            && calls
                .iter()
                .any(|c| c == "POST /api/v1/features/featurestates/")
    );
    assert!(!calls.iter().any(|c| c.contains("/versions/")));
}

#[tokio::test]
async fn provisioning_twice_changes_nothing_the_second_time() {
    let (_s, c, st) = setup(State::default()).await;
    c.provision(
        57058,
        &env(true),
        "release_payment_v2",
        "payment_v2_canary",
        1,
    )
    .await
    .unwrap();
    let writes_before = st
        .lock()
        .unwrap()
        .calls
        .iter()
        .filter(|c| c.starts_with("POST"))
        .count();
    let r = c
        .provision(
            57058,
            &env(true),
            "release_payment_v2",
            "payment_v2_canary",
            1,
        )
        .await
        .unwrap();
    assert!(!r.feature_created && !r.segment_created && !r.override_created && r.override_enabled);
    assert_eq!(
        st.lock()
            .unwrap()
            .calls
            .iter()
            .filter(|c| c.starts_with("POST"))
            .count(),
        writes_before,
        "no write on the second run"
    );
}

#[tokio::test]
async fn existing_resources_are_reused_and_the_segment_percentage_is_reported() {
    let state = State {
        features: vec![json!({ "id": 1, "name": "release_payment_v2", "default_enabled": false })],
        segments: vec![split_segment("5")],
        fsegs: vec![
            json!({ "id": 4, "feature": 1, "segment": 2, "environment": 10, "priority": 0 }),
        ],
        states: vec![
            json!({ "id": 10, "feature": 1, "environment": 10, "enabled": true, "feature_segment": 4 }),
        ],
        ..State::default()
    };
    let (_s, c, st) = setup(state).await;
    let r = c
        .provision(
            57058,
            &env(true),
            "release_payment_v2",
            "payment_v2_canary",
            1,
        )
        .await
        .unwrap();
    assert_eq!(
        (
            r.feature_created,
            r.segment_created,
            r.override_created,
            r.segment_percentage
        ),
        (false, false, false, Some(5)),
        "an existing split is never reset to the initial value"
    );
    assert_eq!(
        st.lock()
            .unwrap()
            .calls
            .iter()
            .filter(|c| c.starts_with("POST"))
            .count(),
        0
    );
}

#[tokio::test]
async fn an_override_the_provider_did_not_keep_is_a_verification_mismatch_not_success() {
    let (_s, c, _st) = setup(State {
        drop_overrides: true,
        ..State::default()
    })
    .await;
    let err = c
        .provision(
            57058,
            &env(true),
            "release_payment_v2",
            "payment_v2_canary",
            1,
        )
        .await
        .unwrap_err();
    assert!(
        matches!(err, ProviderError::VerificationMismatch { .. }),
        "{err:?}"
    );
}

#[tokio::test]
#[ignore = "talks to the real Flagsmith project (idempotent; creates nothing if it already exists)"]
async fn live_provision_is_idempotent_and_verified() {
    let _ = dotenvy::from_path("../../.env");
    let c = FlagsmithClient::new(FlagsmithConfig {
        api_url: std::env::var("FLAGSMITH_API_URL")
            .unwrap_or_else(|_| "https://api.flagsmith.com".into()),
        organisation_key: std::env::var("FLAGSMITH_ORGANIZATION_TOKEN")
            .expect("FLAGSMITH_ORGANIZATION_TOKEN"),
        timeout: Duration::from_secs(30),
    })
    .unwrap();
    let envs = c.list_environments(57058).await.unwrap();
    let dev = envs.into_iter().find(|e| e.name == "Development").unwrap();
    let r = c
        .provision(57058, &dev, "release_payment_v2", "payment_v2_canary", 1)
        .await
        .unwrap();
    println!("live provision: {r:?}");
    assert!(
        r.override_enabled && !r.feature_created && !r.segment_created && !r.override_created,
        "the demo objects already exist: {r:?}"
    );
}
