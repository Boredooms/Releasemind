use anyhow::Result;
use application::coordination::Coordination;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<()> {
    rm_config::load_dotenv();
    observability::init("maintenance-worker");
    let cfg = rm_config::MaintenanceConfig::from_env()?;
    let pool = persistence::connect_lazy(cfg.common.database_url.expose(), 5)?;
    let coordination = Coordination::connect(cfg.common.redis_url.expose(), "rm")
        .await
        .map_err(|e| anyhow::anyhow!("redis: {e}"))?;
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()?;
    let owner = format!("maintenance-{}", uuid::Uuid::now_v7());
    let heartbeat = cfg.heartbeat_url.clone();

    {
        let pool = pool.clone();
        tokio::spawn(async move {
            loop {
                match maintenance_worker::tick(&pool, &coordination, &owner).await {
                    Ok(Some(r)) => {
                        if r.approvals_expired > 0 {
                            tracing::info!(
                                organisations = r.organisations,
                                expired = r.approvals_expired,
                                "approval sweep"
                            );
                        }
                        // Heartbeat only after a healthy pass: silence means the scheduler is broken.
                        if let Some(url) = &heartbeat {
                            if let Err(e) = http.get(url).send().await {
                                tracing::warn!(error = %e.without_url(), "heartbeat failed");
                            }
                        }
                    }
                    Ok(None) => {}
                    Err(e) => tracing::error!(error = %e, "maintenance tick failed"),
                }
                tokio::time::sleep(Duration::from_secs(30)).await;
            }
        });
    }

    api::serve(
        api::health_router(pool),
        cfg.common.bind,
        "maintenance-worker",
    )
    .await?;
    Ok(())
}
