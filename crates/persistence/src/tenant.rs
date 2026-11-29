//! Tenant-scoped transactions. Every tenant query runs inside one of these.
use crate::error::RepoResult;
use domain::OrganizationScope;
use sqlx::{PgPool, Postgres, Transaction};

pub type Tx = Transaction<'static, Postgres>;

/// Begins a transaction as `releasemind_app` with `app.organization_id` bound (RLS fail-closed).
pub async fn begin(pool: &PgPool, scope: OrganizationScope) -> RepoResult<Tx> {
    let mut tx = pool.begin().await?;
    sqlx::query("SET LOCAL ROLE releasemind_app")
        .execute(&mut *tx)
        .await?;
    sqlx::query("SELECT set_config('app.organization_id', $1, true)")
        .bind(scope.id().to_string())
        .execute(&mut *tx)
        .await?;
    Ok(tx)
}

/// Transaction as `releasemind_app` with no tenant bound: only identity tables (no RLS) and
/// SECURITY DEFINER functions are reachable.
pub async fn begin_unscoped(pool: &PgPool) -> RepoResult<Tx> {
    let mut tx = pool.begin().await?;
    sqlx::query("SET LOCAL ROLE releasemind_app")
        .execute(&mut *tx)
        .await?;
    Ok(tx)
}
