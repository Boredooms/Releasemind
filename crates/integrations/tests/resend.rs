//! Contract tests for the Resend adapter against a local HTTP double (test-only), plus one ignored live test.
use integrations::resend::{
    is_plausible_email, mask_email, Email, MailError, ResendClient, ResendConfig,
};
use std::time::Duration;
use wiremock::matchers::{body_partial_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn client(url: &str) -> ResendClient {
    ResendClient::new(ResendConfig {
        api_url: url.into(),
        api_key: "re_test_key".into(),
        from: "ReleaseMind <notifications@example.test>".into(),
        timeout: Duration::from_secs(5),
    })
    .unwrap()
}
fn email<'a>() -> Email<'a> {
    Email {
        to: "approver@example.test",
        subject: "Approve 1% → 5%",
        html: "<p>x</p>",
        text: "x",
        idempotency_key: "approval:a1:approval_requested:h1",
    }
}

#[tokio::test]
async fn send_posts_the_documented_shape_with_bearer_and_idempotency_key() {
    let s = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/emails"))
        .and(header("authorization", "Bearer re_test_key"))
        .and(header("idempotency-key", "approval:a1:approval_requested:h1"))
        .and(body_partial_json(serde_json::json!({ "from": "ReleaseMind <notifications@example.test>", "to": ["approver@example.test"], "subject": "Approve 1% → 5%" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({ "id": "49a3999c-0ce1-4ea6-ab68-afcd6dc2e794" })))
        .expect(1)
        .mount(&s)
        .await;
    assert_eq!(
        client(&s.uri()).send(&email()).await.unwrap(),
        "49a3999c-0ce1-4ea6-ab68-afcd6dc2e794"
    );
}

#[tokio::test]
async fn errors_are_classified_for_retry_or_not() {
    for (status, retry) in [(401u16, false), (422, false), (429, true), (503, true)] {
        let s = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/emails"))
            .respond_with(
                ResponseTemplate::new(status)
                    .set_body_json(serde_json::json!({ "message": "nope" })),
            )
            .mount(&s)
            .await;
        let e = client(&s.uri()).send(&email()).await.unwrap_err();
        assert_eq!(e.is_retryable(), retry, "status {status}: {e:?}");
        if status == 401 {
            assert!(matches!(e, MailError::Unauthorized));
        }
    }
}

#[tokio::test]
async fn last_event_reads_delivery_state() {
    let s = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/emails/abc-123"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(serde_json::json!({ "id": "abc-123", "last_event": "delivered" })),
        )
        .mount(&s)
        .await;
    assert_eq!(
        client(&s.uri())
            .last_event("abc-123")
            .await
            .unwrap()
            .as_deref(),
        Some("delivered")
    );
    assert!(
        client(&s.uri()).last_event("../x").await.is_err(),
        "ids are never spliced into paths unchecked"
    );
}

#[test]
fn masking_and_validation() {
    assert_eq!(mask_email("cdevargho@gmail.com"), "c•••@gmail.com");
    assert!(is_plausible_email("a@b.co"));
    for bad in [
        "", "a", "a@b", "a @b.co", "@b.co", "a@.co", "a@b.co.", "a@b@c.co",
    ] {
        assert!(!is_plausible_email(bad), "{bad}");
    }
}

#[tokio::test]
#[ignore = "sends a real email through Resend to RESEND_LIVE_TO"]
async fn live_send_and_track() {
    let _ = dotenvy::from_path("../../.env");
    let to = std::env::var("RESEND_LIVE_TO").expect("RESEND_LIVE_TO");
    let c = ResendClient::new(ResendConfig {
        api_url: "https://api.resend.com".into(),
        api_key: std::env::var("RESEND_API_KEY").expect("RESEND_API_KEY"),
        from: std::env::var("EMAIL_FROM").expect("EMAIL_FROM"),
        timeout: Duration::from_secs(20),
    })
    .unwrap();
    let key = format!("live-test-{}", uuid::Uuid::new_v4());
    let id = c
        .send(&Email {
            to: &to,
            subject: "ReleaseMind live adapter check",
            html: "<p>Adapter check from the ReleaseMind test suite.</p>",
            text: "Adapter check from the ReleaseMind test suite.",
            idempotency_key: &key,
        })
        .await
        .unwrap();
    println!("sent {id}");
    let mut last = None;
    for _ in 0..12 {
        tokio::time::sleep(Duration::from_secs(5)).await;
        last = c.last_event(&id).await.unwrap();
        println!("last_event {last:?}");
        if last.as_deref() == Some("delivered") {
            break;
        }
    }
    assert!(last.is_some());
}
