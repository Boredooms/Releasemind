//! Structured JSON logging. OTLP export to Better Stack is added in M3.

use tracing_subscriber::{fmt, prelude::*, EnvFilter};

/// Installs the global JSON subscriber. Safe to call once per process.
pub fn init(service: &'static str) {
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info,sqlx=warn"));
    tracing_subscriber::registry()
        .with(filter)
        .with(
            fmt::layer()
                .json()
                .with_current_span(false)
                .with_target(false),
        )
        .init();
    tracing::info!(service, "logging initialised");
}
