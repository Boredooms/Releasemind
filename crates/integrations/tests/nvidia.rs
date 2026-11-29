//! NVIDIA adapter contract tests (recorded shapes) plus an ignored live check.
use integrations::nvidia::{AiError, NvidiaClient, NvidiaConfig, DEFAULT_MODEL};
use serde_json::json;
use std::time::Duration;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn client(server: &MockServer, timeout_ms: u64) -> NvidiaClient {
    NvidiaClient::new(NvidiaConfig {
        api_url: format!("{}/v1", server.uri()),
        api_key: "nv-test-key".into(),
        model: DEFAULT_MODEL.into(),
        timeout: Duration::from_millis(timeout_ms),
    })
    .unwrap()
}

fn ok_body(content: serde_json::Value) -> serde_json::Value {
    json!({ "id": "x", "model": DEFAULT_MODEL, "choices": [{ "index": 0, "message": { "role": "assistant", "content": content }, "finish_reason": "stop" }],
            "usage": { "prompt_tokens": 40, "completion_tokens": 25, "total_tokens": 65, "completion_tokens_details": { "reasoning_tokens": 10 } } })
}

#[tokio::test]
async fn completes_with_bearer_auth_and_reports_token_usage() {
    let s = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/chat/completions"))
        .and(header("authorization", "Bearer nv-test-key"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(ok_body(json!("  Stage 1 passed.  "))),
        )
        .expect(1)
        .mount(&s)
        .await;
    let c = client(&s, 2000)
        .complete("sys", "user", 1024)
        .await
        .unwrap();
    assert_eq!(
        (
            c.text.as_str(),
            c.prompt_tokens,
            c.completion_tokens,
            c.total_tokens
        ),
        ("Stage 1 passed.", 40, 25, 65)
    );
}

#[tokio::test]
async fn a_null_content_reply_is_an_error_not_invented_text() {
    let s = MockServer::start().await;
    Mock::given(path("/v1/chat/completions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(ok_body(json!(null))))
        .mount(&s)
        .await;
    assert_eq!(
        client(&s, 2000).complete("s", "u", 16).await.unwrap_err(),
        AiError::EmptyOutput
    );
}

#[tokio::test]
async fn http_failures_map_to_classes() {
    for (status, expect) in [
        (401u16, AiError::Unauthorized),
        (403, AiError::Unauthorized),
        (503, AiError::Unavailable(503)),
    ] {
        let s = MockServer::start().await;
        Mock::given(path("/v1/chat/completions"))
            .respond_with(ResponseTemplate::new(status))
            .mount(&s)
            .await;
        assert_eq!(
            client(&s, 2000).complete("s", "u", 1024).await.unwrap_err(),
            expect
        );
    }
    let s = MockServer::start().await;
    Mock::given(path("/v1/chat/completions"))
        .respond_with(ResponseTemplate::new(429).insert_header("retry-after", "9"))
        .mount(&s)
        .await;
    assert_eq!(
        client(&s, 2000).complete("s", "u", 1024).await.unwrap_err(),
        AiError::RateLimited {
            retry_after: Some(Duration::from_secs(9))
        }
    );
}

#[tokio::test]
async fn slow_and_malformed_replies() {
    let s = MockServer::start().await;
    Mock::given(path("/v1/chat/completions"))
        .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_millis(600)))
        .mount(&s)
        .await;
    assert_eq!(
        client(&s, 100).complete("s", "u", 1024).await.unwrap_err(),
        AiError::Timeout
    );
    let s = MockServer::start().await;
    Mock::given(path("/v1/chat/completions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "nope": 1 })))
        .mount(&s)
        .await;
    assert!(matches!(
        client(&s, 2000).complete("s", "u", 1024).await,
        Err(AiError::InvalidResponse(_))
    ));
}

#[tokio::test]
async fn lists_models() {
    let s = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": [{ "id": "a/b" }, { "id": "c/d" }] })),
        )
        .mount(&s)
        .await;
    assert_eq!(
        client(&s, 2000).list_models().await.unwrap(),
        ["a/b", "c/d"]
    );
}

#[test]
fn debug_never_prints_the_key() {
    let cfg = NvidiaConfig {
        api_url: "https://x".into(),
        api_key: "nvapi-secret-value".into(),
        model: "m".into(),
        timeout: Duration::from_secs(1),
    };
    assert!(!format!("{cfg:?}").contains("nvapi-secret-value"));
    assert!(!format!("{:?}", NvidiaClient::new(cfg).unwrap()).contains("nvapi-secret-value"));
}

#[tokio::test]
#[ignore = "calls the real NVIDIA API"]
async fn live_completion_returns_text_and_token_usage() {
    let _ = dotenvy::from_path("../../.env");
    let key = std::env::var("NVIDIA_API_KEY").expect("NVIDIA_API_KEY");
    let url = std::env::var("NVIDIA_API_URL")
        .unwrap_or_else(|_| "https://integrate.api.nvidia.com/v1".into());
    let c = NvidiaClient::new(NvidiaConfig {
        api_url: url,
        api_key: key,
        model: std::env::var("NVIDIA_MODEL").unwrap_or_else(|_| DEFAULT_MODEL.into()),
        timeout: Duration::from_secs(60),
    })
    .unwrap();
    assert!(c
        .list_models()
        .await
        .unwrap()
        .iter()
        .any(|m| m == c.model()));
    let out = c
        .complete(
            "You answer in one short sentence.",
            "State what a feature flag is.",
            1500,
        )
        .await
        .unwrap();
    println!(
        "live: model={} tokens={}+{} latency={}ms text={:?}",
        out.model,
        out.prompt_tokens,
        out.completion_tokens,
        out.latency_ms,
        out.text.chars().take(80).collect::<String>()
    );
    assert!(!out.text.is_empty() && out.total_tokens > 0);
}
