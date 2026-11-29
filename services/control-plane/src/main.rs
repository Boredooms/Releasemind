use anyhow::Result;
use control_plane::{router, AppState};
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<()> {
    rm_config::load_dotenv();
    observability::init("control-plane");
    let cfg = rm_config::ControlPlaneConfig::from_env()?;
    let pool = persistence::connect_lazy(cfg.common.database_url.expose(), 10)?;
    let mut state = AppState::from_config(&cfg, pool).map_err(|e| anyhow::anyhow!("{e}"))?;
    state.redis = Some(
        application::coordination::Coordination::connect(cfg.common.redis_url.expose(), "rm")
            .await
            .map_err(|e| anyhow::anyhow!("redis: {e}"))?,
    );
    let state = Arc::new(state);
    let app = router(state, &cfg.allowed_origins);
    api::serve(app, cfg.common.bind, "control-plane").await?;
    Ok(())
}
