//! Cross-cutting application services.
//!
//! `coordination` is the only place Redis is used: rate limiting, short-lived distributed locks and
//! nothing else. Durable state and the job queue live in PostgreSQL (the outbox), never in Redis.
pub mod coordination;
