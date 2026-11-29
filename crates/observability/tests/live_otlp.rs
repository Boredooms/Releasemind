//! Sends one marked log line to Better Stack through the real OTLP exporter. Ignored by default.
//! `cargo test -p releasemind-observability --test live_otlp -- --ignored --nocapture`
#[test]
#[ignore = "exports a real log line to Better Stack"]
fn live_otlp_log_line_is_exported() {
    let _ = dotenvy::from_path("../../.env");
    assert!(
        matches!(
            observability::export_target(
                std::env::var("OTEL_EXPORTER_OTLP_ENDPOINT").ok().as_deref(),
                std::env::var("BETTERSTACK_SOURCE_TOKEN").ok().as_deref()
            ),
            observability::Export::Otlp { .. }
        ),
        "OTEL_EXPORTER_OTLP_ENDPOINT and BETTERSTACK_SOURCE_TOKEN must be set"
    );
    observability::init("releasemind-live-check");
    let marker = format!("releasemind-otlp-exporter-{}", std::process::id());
    tracing::info!(marker = %marker, "live tail check from the ReleaseMind OTLP exporter");
    observability::shutdown().expect("OTLP export to Better Stack failed");
    println!("exported marker: {marker}");
}
