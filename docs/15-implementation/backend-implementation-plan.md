# Backend Implementation Plan

## Purpose

Order the Rust work so each service becomes useful incrementally.

## Scope

Services and crates.

## Order

| Step | Work | Proof |
| --- | --- | --- |
| 1 | Workspace + shared crates (`domain`, `types`, `config`, `telemetry`) | `cargo check` |
| 2 | `db` crate: pool, scope, migrator check | connection + tenant query test |
| 3 | `auth`: JWT verification, membership resolution | token edge-case tests |
| 4 | control-plane: health, system-status | `/health/ready` 200 |
| 5 | releases: create/list/get + state machine | transition tests |
| 6 | audit + outbox write path | audit per transition |
| 7 | `provider`: Flagsmith adapter + mock | fault-mode tests |
| 8 | orchestrator: relay, apply, verify, reconcile | mismatch pauses |
| 9 | approvals + notifications | approve/expire tests |
| 10 | telemetry-engine: ingest → counters → windows → metrics | canonical fixtures |
| 11 | guardrail evaluation + decision API | pass/block/unknown |
| 12 | ingress: GitHub webhooks | signature tests |
| 13 | maintenance: expiry, retention, drift | double-run safe |
| 14 | OpenAPI generation + contract check | drift gate |

## Per-service minimum

Every service ships with: config validation (fail fast), `/health/live` + `/health/ready`, tracing spans, metrics, graceful shutdown, and a startup migration check.

## Code rules

- Handlers: parse → authorise → call service → map errors. No SQL.
- Repositories: take `OrganizationScope`; no optional tenant filters.
- Domain: pure functions, no I/O, full unit coverage of rules.
- Errors: thiserror enums with stable codes.

## Definition of done per step

Unit tests green, one integration test, docs consistent, no `unwrap` on input, clippy clean.

## Traps

| Trap | Consequence |
| --- | --- |
| Writing the orchestrator before the outbox | no recovery path |
| Provider calls outside the adapter | untestable, unverified shapes leak |
| Business rules in handlers | duplicated logic and drift |
| Skipping the migration check | runtime schema mismatch |

## Acceptance criteria

- Steps 1–14 complete for MVP.
- Each step's proof recorded.
- No service without health endpoints.

## Related documents

- [crate-architecture](../03-backend/crate-architecture.md)
- [rust-workspace](../03-backend/rust-workspace.md)
