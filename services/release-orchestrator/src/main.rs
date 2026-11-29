use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    rm_config::load_dotenv();
    observability::init("release-orchestrator");
    let cfg = rm_config::release_orchestrator_from_env()?;
    let pool = persistence::connect_lazy(cfg.database_url.expose(), 10)?;
    let app = api::health_router(pool);
    api::serve(app, cfg.bind, "release-orchestrator").await?;
    Ok(())
}
