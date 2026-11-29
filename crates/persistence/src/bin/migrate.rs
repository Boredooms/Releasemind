//! Applies `migrations/` using DATABASE_DIRECT_URL (never the pooled URL).
use anyhow::{Context, Result};
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> Result<()> {
    rm_config::load_dotenv();
    let url = rm_config::process_env("DATABASE_DIRECT_URL")
        .context("missing required environment variable: DATABASE_DIRECT_URL")?;
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect(&url)
        .await
        .context("connect failed")?;
    persistence::MIGRATOR
        .run(&pool)
        .await
        .context("migration failed")?;
    println!("migrations applied");
    Ok(())
}
