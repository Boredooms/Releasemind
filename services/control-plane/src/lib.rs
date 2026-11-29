//! Control-plane: the management API (Clerk-authenticated, tenant-scoped).
mod connections;
mod error;
mod extract;
mod insights;
mod routes;

pub use error::ApiError;
pub use extract::{AppState, Tenant};
pub use routes::router;
