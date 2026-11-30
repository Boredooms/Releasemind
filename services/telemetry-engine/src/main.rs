use anyhow::Result;
use application::coordination::Coordination;
use std::sync::Arc;
use telemetry_engine::{closer_tick, router, AppState, CLOSER_INTERVAL};

#[tokio::main]
async fn main() -> Result<()> {
    rm_config::load_dotenv();
    observability::init("telemetry-engine");
    let cfg = rm_config::TelemetryConfig::from_env()?;
    let pool = persistence::connect_lazy(cfg.common.database_url.expose(), 3)?;
    api::spawn_peer_wake(pool.clone(), rm_config::process_env("PEER_WAKE_URLS"));
    let coordination = Coordination::connect(cfg.common.redis_url.expose(), "rm")
        .await
        .map_err(|e| anyhow::anyhow!("redis: {e}"))?;
    let production = cfg.common.app_env.is_production();

    let owner = format!("telemetry-{}", uuid::Uuid::now_v7());
    {
        let (pool, coordination) = (pool.clone(), coordination.clone());
        tokio::spawn(async move {
            loop {
                match closer_tick(&pool, &coordination, &owner, production).await {
                    Ok(n) if n > 0 => tracing::info!(closed = n, "closer tick"),
                    Ok(_) => {}
                    Err(e) => tracing::error!(error = %e, "closer tick failed"),
                }
                tokio::time::sleep(CLOSER_INTERVAL).await;
            }
        });
    }

    let state = Arc::new(AppState {
        pool,
        limiter: Arc::new(coordination),
        identity_salt: cfg.identity_salt.expose().to_string(),
        rate_limit_per_min: cfg.ingest_rate_limit_per_min,
        max_batch_events: cfg.max_batch_events,
    });
    api::serve(router(state), cfg.common.bind, "telemetry-engine").await?;
    Ok(())
}
