use anyhow::Result;
use integrations::flagsmith::{FlagsmithClient, FlagsmithConfig};
use release_orchestrator::Orchestrator;
use std::sync::Arc;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<()> {
    rm_config::load_dotenv();
    observability::init("release-orchestrator");
    let cfg = rm_config::OrchestratorConfig::from_env()?;
    let pool = persistence::connect_lazy(cfg.common.database_url.expose(), 3)?;
    let provider = FlagsmithClient::new(FlagsmithConfig {
        api_url: cfg.flagsmith_api_url.clone(),
        organisation_key: cfg.flagsmith_organization_token.expose().to_string(),
        timeout: Duration::from_secs(20),
    })
    .map_err(|e| anyhow::anyhow!("flagsmith client: {e}"))?;
    let secrets = integrations::secrets::SecretBox::from_base64(
        cfg.encryption_key.expose(),
        i16::try_from(cfg.encryption_key_version).unwrap_or(1),
    )
    .map_err(|e| anyhow::anyhow!("{e}"))?;
    let resolver = Arc::new(release_orchestrator::StoredCredentials {
        pool: pool.clone(),
        secrets,
        api_url: cfg.flagsmith_api_url.clone(),
    });
    let orchestrator = Arc::new(
        Orchestrator::new(
            pool.clone(),
            Arc::new(provider),
            format!("orchestrator-{}", uuid::Uuid::now_v7()),
        )
        .with_resolver(resolver),
    );

    let heartbeat = cfg.heartbeat_url.clone();
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()?;
    let worker = orchestrator.clone();
    tokio::spawn(async move {
        worker
            .run_forever(Duration::from_secs(2), |tick| {
                let heartbeat = heartbeat.clone();
                let http = http.clone();
                async move {
                    match tick {
                        Ok(t) => {
                            if t.claimed > 0 || t.webhooks > 0 {
                                tracing::info!(
                                    claimed = t.claimed,
                                    completed = t.completed,
                                    retried = t.retried,
                                    dead_lettered = t.dead_lettered,
                                    webhooks = t.webhooks,
                                    "outbox tick"
                                );
                            }
                            // Heartbeat only after a healthy tick: silence means the loop is broken.
                            if let Some(url) = heartbeat {
                                if let Err(e) = http.get(url).send().await {
                                    tracing::warn!(error = %e.without_url(), "heartbeat failed");
                                }
                            }
                        }
                        Err(e) => tracing::error!(error = %e, "outbox tick failed"),
                    }
                }
            })
            .await;
    });

    api::spawn_peer_wake(pool.clone(), rm_config::process_env("PEER_WAKE_URLS"));
    let app = api::health_router(pool);
    api::serve(app, cfg.common.bind, "release-orchestrator").await?;
    Ok(())
}
