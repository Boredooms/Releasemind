use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    rm_config::load_dotenv();
    observability::init("telemetry-engine");
    let cfg = rm_config::telemetry_engine_from_env()?;
    let pool = persistence::connect_lazy(cfg.database_url.expose(), 10)?;
    let app = api::health_router(pool);
    api::serve(app, cfg.bind, "telemetry-engine").await?;
    Ok(())
}
