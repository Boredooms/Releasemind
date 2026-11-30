//! Shared HTTP plumbing: health routes and the serve loop.

use axum::{extract::State, http::StatusCode, routing::get, Json, Router};
use serde_json::{json, Value};
use sqlx::PgPool;
use std::net::SocketAddr;
use std::time::{Duration, Instant};
use tower_http::trace::TraceLayer;

pub fn health_router(pool: PgPool) -> Router {
    Router::new()
        .route("/health/live", get(live))
        .route("/health/ready", get(ready))
        .with_state(pool)
}

async fn live() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}

async fn ready(State(pool): State<PgPool>) -> (StatusCode, Json<Value>) {
    match persistence::ping(&pool).await {
        Ok(()) => (
            StatusCode::OK,
            Json(json!({ "status": "ready", "database": "ok" })),
        ),
        Err(e) => {
            tracing::warn!(error = %e, "readiness: database ping failed");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "status": "not_ready", "database": "unreachable" })),
            )
        }
    }
}

/// Render free-plan services sleep without inbound traffic (ADR-029). For 15 minutes after start, and for as long
/// as the backend has work (an active release or undispatched outbox rows), this pings each peer's
/// `/health/live` once a minute so the services wake and stay awake together. `urls` is the comma-separated
/// `PEER_WAKE_URLS`; unset or empty disables it (local runs).
pub fn spawn_peer_wake(pool: PgPool, urls: Option<String>) {
    let urls: Vec<String> = urls
        .unwrap_or_default()
        .split(',')
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty())
        .collect();
    if urls.is_empty() {
        return;
    }
    tokio::spawn(async move {
        let http = match reqwest::Client::builder()
            .timeout(Duration::from_secs(90))
            .build()
        {
            Ok(c) => c,
            Err(e) => {
                tracing::warn!(error = %e, "peer wake disabled: http client");
                return;
            }
        };
        let started = Instant::now();
        let mut tick = tokio::time::interval(Duration::from_secs(60));
        loop {
            tick.tick().await;
            // A database error counts as work: staying awake is the safe side.
            let busy = started.elapsed() < Duration::from_secs(900)
                || persistence::backend_has_work(&pool).await.unwrap_or(true);
            if !busy {
                continue;
            }
            for url in &urls {
                let (http, url) = (http.clone(), url.clone());
                tokio::spawn(async move {
                    if let Err(e) = http.get(&url).send().await {
                        tracing::warn!(error = %e.without_url(), "peer wake failed");
                    }
                });
            }
        }
    });
}

/// Serves `router` until SIGINT/ctrl-c.
pub async fn serve(router: Router, addr: SocketAddr, service: &'static str) -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(service, %addr, "listening");
    axum::serve(listener, router.layer(TraceLayer::new_for_http()))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
}
