//! Applies `migrations/` using DATABASE_DIRECT_URL (never the pooled URL).
//! `migrate --check` is read-only: it lists pending migrations and exits 1 if any exist.
use anyhow::{Context, Result};
use sqlx::postgres::PgPoolOptions;
use std::collections::HashSet;

#[tokio::main]
async fn main() -> Result<()> {
    rm_config::load_dotenv();
    let check = std::env::args().any(|a| a == "--check");
    let url = rm_config::process_env("DATABASE_DIRECT_URL")
        .context("missing required environment variable: DATABASE_DIRECT_URL")?;
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect(&url)
        .await
        .context("connect failed")?;
    if check {
        let applied: HashSet<i64> = sqlx::query_scalar(
            "SELECT version FROM _sqlx_migrations WHERE success ORDER BY version",
        )
        .fetch_all(&pool)
        .await
        .unwrap_or_default()
        .into_iter()
        .collect();
        let pending: Vec<_> = persistence::MIGRATOR
            .iter()
            .filter(|m| !applied.contains(&m.version))
            .map(|m| format!("{:04}_{}", m.version, m.description))
            .collect();
        println!(
            "applied {} of {} migrations; pending: {}",
            applied.len(),
            persistence::MIGRATOR.iter().count(),
            if pending.is_empty() {
                "none".to_string()
            } else {
                pending.join(", ")
            }
        );
        std::process::exit(if pending.is_empty() { 0 } else { 1 });
    }
    persistence::MIGRATOR
        .run(&pool)
        .await
        .context("migration failed")?;
    println!("migrations applied");
    Ok(())
}
