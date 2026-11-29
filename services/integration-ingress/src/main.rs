use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    rm_config::load_dotenv();
    observability::init("integration-ingress");
    let cfg = rm_config::integration_ingress_from_env()?;
    let pool = persistence::connect_lazy(cfg.database_url.expose(), 10)?;
    let app = api::health_router(pool);
    api::serve(app, cfg.bind, "integration-ingress").await?;
    Ok(())
}
