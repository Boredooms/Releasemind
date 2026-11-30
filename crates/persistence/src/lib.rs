//! PostgreSQL access. M0 provides pooling and a liveness ping.

pub mod ai;
pub mod approvals;
pub mod audit;
pub mod error;
pub mod github;
pub mod identity;
pub mod integrations;
pub mod notifications;
pub mod outbox;
pub mod projects;
pub mod queries;
pub mod releases;
pub mod rollout;
pub mod telemetry;
pub mod telemetry_read;
pub mod tenant;

use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::PgPool;
use std::str::FromStr;
use std::time::Duration;

/// Every query goes through here: unnamed statements work behind Supabase's transaction pooler,
/// which cannot reuse named prepared statements across pooled connections.
pub(crate) fn q(sql: &str) -> sqlx::query::Query<'_, sqlx::Postgres, sqlx::postgres::PgArguments> {
    sqlx::query(sql).persistent(false)
}

/// Embedded migrations (migrations/ at the repository root).
pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("../../migrations");

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("invalid database url")]
    InvalidUrl,
    #[error("database error: {0}")]
    Sqlx(#[from] sqlx::Error),
}

/// Builds a lazily-connecting pool so the process can boot before the database
/// is reachable; `/health/ready` reports the real state.
pub fn connect_lazy(url: &str, max_connections: u32) -> Result<PgPool, DbError> {
    let mut opts = PgConnectOptions::from_str(url).map_err(|_| DbError::InvalidUrl)?;
    // Supabase's transaction pooler (port 6543) cannot reuse prepared statements, and because sqlx sends
    // Parse and Bind in separate round trips it can still fail with "unnamed prepared statement does not
    // exist" when the pooler switches backends between them. Deployed services therefore use the session
    // pooler (port 5432); 6543 remains usable for local runs and tests.
    if opts.get_port() == 6543 {
        opts = opts.statement_cache_capacity(0);
    }
    Ok(PgPoolOptions::new()
        .max_connections(max_connections)
        .acquire_timeout(Duration::from_secs(3))
        // The hosted pooler drops idle client connections and a cancelled request can leave one mid-transaction;
        // recycle connections well before either happens so readiness never sees a dead socket.
        .idle_timeout(Duration::from_secs(60))
        .max_lifetime(Duration::from_secs(600))
        .test_before_acquire(true)
        .connect_lazy_with(opts))
}

/// True while the backend has work that needs every service awake: an active release (running, awaiting
/// approval or paused) or outbox rows not yet dispatched. Cross-tenant, through SECURITY DEFINER functions.
pub async fn backend_has_work(pool: &PgPool) -> Result<bool, DbError> {
    let busy: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM orgs_with_active_releases()) \
         OR COALESCE((SELECT pending FROM outbox_stats()), 0) > 0",
    )
    .fetch_one(pool)
    .await?;
    Ok(busy)
}

pub async fn ping(pool: &PgPool) -> Result<(), DbError> {
    q("SELECT 1").execute(pool).await?;
    Ok(())
}
