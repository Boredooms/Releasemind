use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    rm_config::load_dotenv();
    observability::init("maintenance-worker");
    let cfg = rm_config::maintenance_worker_from_env()?;
    let pool = persistence::connect_lazy(cfg.database_url.expose(), 10)?;
    let app = api::health_router(pool);
    api::serve(app, cfg.bind, "maintenance-worker").await?;
    Ok(())
}
