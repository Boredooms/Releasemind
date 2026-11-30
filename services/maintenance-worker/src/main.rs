use anyhow::Result;
use application::coordination::Coordination;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<()> {
    rm_config::load_dotenv();
    observability::init("maintenance-worker");
    let cfg = rm_config::MaintenanceConfig::from_env()?;
    let pool = persistence::connect_lazy(cfg.common.database_url.expose(), 2)?;
    let coordination = Coordination::connect(cfg.common.redis_url.expose(), "rm")
        .await
        .map_err(|e| anyhow::anyhow!("redis: {e}"))?;
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()?;
    let owner = format!("maintenance-{}", uuid::Uuid::now_v7());
    let notifier = maintenance_worker::Notifier {
        mail: match &cfg.email {
            Some(e) => Some(
                integrations::resend::ResendClient::new(integrations::resend::ResendConfig {
                    api_url: "https://api.resend.com".into(),
                    api_key: e.resend_api_key.expose().to_string(),
                    from: e.from.clone(),
                    timeout: Duration::from_secs(15),
                })
                .map_err(|e| anyhow::anyhow!("resend: {e}"))?,
            ),
            None => {
                tracing::warn!("RESEND_API_KEY or EMAIL_FROM not set: approval emails will be recorded as failed");
                None
            }
        },
        app_base_url: cfg.app_base_url.clone(),
    };
    {
        let pool = pool.clone();
        let worker = owner.clone();
        tokio::spawn(async move {
            loop {
                match notifier.run_once(&pool, &worker).await {
                    Ok(r) if r.events + r.delivery_checked > 0 => tracing::info!(
                        events = r.events,
                        sent = r.sent,
                        failed = r.failed,
                        skipped = r.skipped,
                        delivery_checked = r.delivery_checked,
                        "notifications"
                    ),
                    Ok(_) => {}
                    Err(e) => tracing::error!(error = %e, "notification pass failed"),
                }
                tokio::time::sleep(Duration::from_secs(10)).await;
            }
        });
    }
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

    api::spawn_peer_wake(pool.clone(), rm_config::process_env("PEER_WAKE_URLS"));
    api::serve(
        api::health_router(pool),
        cfg.common.bind,
        "maintenance-worker",
    )
    .await?;
    Ok(())
}
