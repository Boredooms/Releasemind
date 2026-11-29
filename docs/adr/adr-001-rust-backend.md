# ADR-001: Rust backend with Axum

## Status

Accepted — 2026-11-28.

## Context

ReleaseMind coordinates stateful, ordered operations against an external provider, with correctness invariants (no unverified "applied", exactly one active stage) that must hold under concurrency and restarts. The service set is five small services sharing domain logic, deployed on modest instances.

## Decision

Implement all backend services in Rust (Tokio, Axum, SQLx) in a single Cargo workspace with shared crates.

## Rationale

- Type system expresses invariants (enums, no nullable state leakage).
- SQLx compile-time query checking reduces schema drift.
- Predictable memory and CPU on small instances; no GC pauses during window closes.
- One binary per service, small images, fast cold starts.
- Shared crates avoid duplicating domain rules across five services.

## Consequences

| Positive | Negative |
| --- | --- |
| Strong invariants, fast, small images | slower feature velocity than TypeScript |
| Shared domain crate | longer compile times; needs caching |
| Explicit error types | more boilerplate than exceptions |

Rejected alternatives: TypeScript/Node (faster iteration, weaker type guarantees at the SQL boundary, heavier runtime), Go (good fit, but Rust chosen for the type-level state machine), Python/FastAPI (the brief's example; rejected for concurrency and typing).

## Related

- [rust-workspace](../03-backend/rust-workspace.md)
- [ADR-003](adr-003-axum.md)
