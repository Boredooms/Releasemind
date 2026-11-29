# Crate Architecture

## Purpose

Define every crate, its responsibility, its public surface and its allowed dependencies, so shared code does not become a tangle.

## Scope

Crates under `crates/` and their relation to services. Layering rationale in [component-architecture](../02-architecture/component-architecture.md).

## Crate table

| Crate | Responsibility | Depends on | Public surface |
| --- | --- | --- | --- |
| `releasemind-domain` | Entities, value objects, state machine, guardrail engine, policy types | nothing but std/serde/chrono/uuid/thiserror | pure functions + types |
| `releasemind-application` | Use cases, transaction orchestration, outbox publishing, ports (traits) | domain | service structs + port traits |
| `releasemind-persistence` | SQLx repositories, row mapping, migrations runtime | domain, application (ports) | repo impls |
| `releasemind-events` | Event envelope, types, serialisation, dedupe helpers | domain | `Event`, `EventType` |
| `releasemind-auth` | JWT verification, JWKS cache, permission checks, extractors | domain | `AuthUser`, `require_permission` |
| `releasemind-integrations` | Flagsmith, GitHub, Resend adapters; retry, breaker, verification DTOs | domain, events | `FlagProvider` impls |
| `releasemind-policy-engine` | Guardrail evaluation, thresholds, sample sufficiency, hashing | domain | `evaluate(inputs, policy) -> Decision` |
| `releasemind-observability` | tracing init, OTel setup, redaction, metrics helpers | none | `init_tracing(cfg)` |
| `releasemind-config` | Typed env config structs per service, validation | none | `ControlPlaneConfig`, … |
| `releasemind-api` | Shared Axum helpers: error mapping, pagination, extractors, response envelope | domain, auth | `ApiError`, `Page<T>` |
| `releasemind-testing` | Fixtures, builders, mock provider, test DB harness | all (dev) | test utilities |
| `releasemind-cache` | Redis client, key builder, lock primitives, fallback bucket | config | `Cache`, `Lock` |

## Dependency graph

```mermaid
flowchart BT
  DOM[domain] --> APP[application]
  APP --> PER[persistence]
  APP --> INT[integrations]
  APP --> EVT[events]
  API[api] --> APP
  AUTH[auth] --> API
  POL[policy-engine] --> APP
  CFG[config] --> API
  OBS[observability] --> API
  CACHE[cache] --> APP
  TEST[testing] --> PER
```

Arrows point from dependency to dependent. `domain` has no internal dependencies, which keeps the state machine trivially testable and forbids accidental I/O.

## Forbidden dependencies

| Crate | Must not depend on |
| --- | --- |
| `domain` | `sqlx`, `reqwest`, `axum`, `tokio` (except `tokio` for nothing) |
| `application` | `axum` (no HTTP types), provider JSON DTOs |
| `persistence` | `integrations`, `axum` |
| `integrations` | `persistence` (adapters return data, not SQL) |
| `api` | `persistence` directly (must go through application) |

Enforced by `cargo deny` bans plus a CI script reading `cargo metadata`.

## Ports (traits) in `application`

```rust
// illustrative
pub trait FlagProvider: Send + Sync {
    async fn read_segment(&self, req: ReadSegment) -> Result<SegmentView, ProviderError>;
    async fn set_segment_percentage(&self, req: SetPercentage) -> Result<WriteOutcome, ProviderError>;
    async fn evaluate(&self, req: Evaluate) -> Result<Evaluation, ProviderError>;
}
pub trait Clock: Send + Sync { fn now(&self) -> DateTime<Utc>; }
pub trait ReleaseRepo: Send + Sync { /* scoped queries */ }
```

Adapters implement these; the domain never knows a provider exists.

## Service composition

Each service `main.rs` does: load config → init tracing → connect pool → build adapters → build application services → build router → serve with graceful shutdown. No business logic in `main.rs`.

## Versioning

Crates are workspace-internal (`version = "0.1.0"`, `publish = false`). No semver discipline needed until external distribution.

## Dependencies

[rust-workspace](rust-workspace.md).

## Acceptance criteria

- `cargo metadata` + ban script reject the forbidden edges.
- `domain` crate builds for `wasm32-unknown-unknown` (proves no I/O leakage).
- Every trait in `application` has an in-memory implementation for tests.

## Related documents

- [component-architecture](../02-architecture/component-architecture.md)
- [rust-coding-standards](rust-coding-standards.md)
