//! Pure domain model: roles, permissions, tenant scope and the release state machine.
pub mod authz;
pub mod policy;
pub mod release;
pub mod scope;

pub use authz::{Permission, Role};
pub use release::{transition, Command, Outcome, ReleaseStatus, Required, TransitionError};
pub use scope::OrganizationScope;
