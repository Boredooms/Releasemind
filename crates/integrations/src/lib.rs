//! Provider adapters. Every provider path, header and payload shape lives inside its adapter
//! module; nothing outside this crate builds a provider URL.
pub mod flagsmith;
pub mod github;
pub mod nvidia;
pub mod resend;
pub mod secrets;
