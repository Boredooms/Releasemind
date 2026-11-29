//! Structured JSON logging to stdout, plus OTLP/HTTP (JSON) log export to Better Stack when configured.
//!
//! Export is enabled only when both `OTEL_EXPORTER_OTLP_ENDPOINT` (the source's ingesting host, e.g.
//! `https://<host>.betterstackdata.com`) and `BETTERSTACK_SOURCE_TOKEN` are set. Logs are posted to
//! `{endpoint}/v1/logs` with `Authorization: Bearer <source token>`.
//! Verified 2026-11-29 against the live ingesting host: valid token → 200, wrong token → 401
//! (<https://betterstack.com/docs/logs/ingesting-data/http/traces/> documents the OTLP paths).
//! The exporter brings its own reqwest 0.13; its 'reqwest-rustls' feature is required, otherwise every HTTPS
//! export fails with a bare network error.
use opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge;
use opentelemetry_otlp::{LogExporter, Protocol, WithExportConfig, WithHttpConfig};
use opentelemetry_sdk::logs::SdkLoggerProvider;
use opentelemetry_sdk::Resource;
use std::collections::HashMap;
use std::sync::OnceLock;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

static PROVIDER: OnceLock<SdkLoggerProvider> = OnceLock::new();

/// Where logs go, decided from configuration. Never holds the token in a printable form.
#[derive(Debug, PartialEq, Eq)]
pub enum Export {
    StdoutOnly,
    Otlp { logs_url: String },
}

/// Pure decision so it can be tested: export only with both an https endpoint and a token.
pub fn export_target(endpoint: Option<&str>, token: Option<&str>) -> Export {
    match (
        endpoint.map(str::trim).filter(|e| !e.is_empty()),
        token.map(str::trim).filter(|t| !t.is_empty()),
    ) {
        (Some(e), Some(_)) => {
            let base = if e.starts_with("http://") || e.starts_with("https://") {
                e.to_string()
            } else {
                format!("https://{e}")
            };
            Export::Otlp {
                logs_url: format!("{}/v1/logs", base.trim_end_matches('/')),
            }
        }
        _ => Export::StdoutOnly,
    }
}

fn otlp_provider(
    service: &'static str,
    logs_url: &str,
    token: &str,
) -> Result<SdkLoggerProvider, String> {
    let mut headers = HashMap::new();
    headers.insert("Authorization".to_string(), format!("Bearer {token}"));
    let exporter = LogExporter::builder()
        .with_http()
        .with_protocol(Protocol::HttpJson)
        .with_endpoint(logs_url)
        .with_headers(headers)
        .build()
        .map_err(|e| e.to_string())?;
    let name = std::env::var("OTEL_SERVICE_NAME")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| service.to_string());
    Ok(SdkLoggerProvider::builder()
        .with_resource(Resource::builder().with_service_name(name).build())
        .with_batch_exporter(exporter)
        .build())
}

/// Selects ring as the process-wide rustls provider. Without it, any TLS connection (hosted Postgres,
/// rediss://, HTTPS) panics because more than one provider is compiled in. Idempotent.
pub fn install_crypto_provider() {
    let _ = rustls::crypto::ring::default_provider().install_default();
}

/// Installs the TLS provider and the global subscriber. Safe to call once per process.
pub fn init(service: &'static str) {
    install_crypto_provider();
    let filter =
        || EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info,sqlx=warn"));
    let stdout = fmt::layer()
        .json()
        .with_current_span(false)
        .with_target(false);
    let endpoint = std::env::var("OTEL_EXPORTER_OTLP_ENDPOINT").ok();
    let token = std::env::var("BETTERSTACK_SOURCE_TOKEN").ok();
    match export_target(endpoint.as_deref(), token.as_deref()) {
        Export::Otlp { logs_url } => {
            match otlp_provider(service, &logs_url, token.as_deref().unwrap_or_default()) {
                Ok(provider) => {
                    // The exporter's own HTTP logs must not be fed back into the exporter.
                    let otel = OpenTelemetryTracingBridge::new(&provider).with_filter(
                        filter()
                            .add_directive("reqwest=off".parse().expect("directive"))
                            .add_directive("hyper=off".parse().expect("directive"))
                            .add_directive("opentelemetry=off".parse().expect("directive")),
                    );
                    tracing_subscriber::registry()
                        .with(filter())
                        .with(stdout)
                        .with(otel)
                        .init();
                    let _ = PROVIDER.set(provider);
                    tracing::info!(service, export = "otlp", "logging initialised");
                }
                Err(e) => {
                    tracing_subscriber::registry()
                        .with(filter())
                        .with(stdout)
                        .init();
                    tracing::warn!(service, error = %e, "OTLP exporter could not be built; logging to stdout only");
                }
            }
        }
        Export::StdoutOnly => {
            tracing_subscriber::registry()
                .with(filter())
                .with(stdout)
                .init();
            tracing::info!(service, export = "stdout", "logging initialised");
        }
    }
}

/// Flushes buffered log records and reports whether the export succeeded. Call before a graceful exit.
pub fn shutdown() -> Result<(), String> {
    match PROVIDER.get() {
        Some(p) => {
            p.force_flush().map_err(|e| e.to_string())?;
            p.shutdown().map_err(|e| e.to_string())
        }
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_single_crypto_provider_is_installed() {
        install_crypto_provider();
        install_crypto_provider();
        assert!(rustls::crypto::CryptoProvider::get_default().is_some());
    }
    #[test]
    fn export_needs_both_endpoint_and_token() {
        assert_eq!(export_target(None, Some("t")), Export::StdoutOnly);
        assert_eq!(
            export_target(Some("https://x.betterstackdata.com"), None),
            Export::StdoutOnly
        );
        assert_eq!(export_target(Some("  "), Some("t")), Export::StdoutOnly);
        assert_eq!(
            export_target(Some("https://x.betterstackdata.com/"), Some("t")),
            Export::Otlp {
                logs_url: "https://x.betterstackdata.com/v1/logs".into()
            }
        );
        assert_eq!(
            export_target(Some("x.betterstackdata.com"), Some("t")),
            Export::Otlp {
                logs_url: "https://x.betterstackdata.com/v1/logs".into()
            }
        );
    }
}
