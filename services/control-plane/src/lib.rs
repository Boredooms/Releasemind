//! Control-plane: the management API (Clerk-authenticated, tenant-scoped).
mod ai_changes;
mod api_keys;
mod connections;
mod error;
mod extract;
mod github_api;
mod insights;
mod routes;
mod telemetry_api;

pub use error::ApiError;
pub use extract::{AppState, Tenant};
pub use routes::router;
