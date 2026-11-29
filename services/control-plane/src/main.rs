use anyhow::Result;
use control_plane::{router, AppState};
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<()> {
    rm_config::load_dotenv();
    observability::init("control-plane");
    let cfg = rm_config::ControlPlaneConfig::from_env()?;
    let pool = persistence::connect_lazy(cfg.common.database_url.expose(), 10)?;
    let state = Arc::new(AppState::from_config(&cfg, pool).map_err(|e| anyhow::anyhow!("{e}"))?);
    let app = router(state, &cfg.allowed_origins);
    api::serve(app, cfg.common.bind, "control-plane").await?;
    Ok(())
}
