# Integration Testing

## Purpose

Define tests that exercise real PostgreSQL, Redis and HTTP surfaces.

## Scope

Service-level integration.

## Environment

| Component | How |
| --- | --- |
| PostgreSQL | CI service container with the real schema migrated via `sqlx migrate run`, one database per test |
| Redis | CI service container; tests use a unique key prefix and clean up |
| Providers | mock servers ([flagsmith-mock-testing](flagsmith-mock-testing.md), GitHub stub) |
| Time | `tokio::time::pause` for window closure; clock trait for business time |

## Isolation pattern

```rust
#[sqlx::test(migrations = "../../migrations")]
async fn advance_verifies_provider_state(pool: PgPool) { /* … */ }
```

Each test gets a fresh database, so tests can run in parallel and never share state. Cross-tenant tests create two organisations inside one database on purpose.

## What is covered

| Area | Tests |
| --- | --- |
| Repositories | invariants: one active stage, unique operation key, idempotent transition |
| Outbox relay | claim, execute, complete, retry, dead letter, restart safety |
| Window close | boundary, late data, recomputation |
| Handlers | status codes, permission denials, idempotency replay |
| Verification | match/mismatch/drift against the mock provider |
| Approvals | creation, expiry sweep, consumption |

## Determinism rules

- No `sleep` for ordering: use job claim loops with explicit steps.
- Time-based tests use the paused clock, then `advance()`.
- Provider mocks respond deterministically per scenario name.

## Failure injection

The mock provider can be told to: return 500 N times, timeout, return stale config, return a different split. Tests assert the product's reaction (retry, mismatch, pause), not the mock's internals.

## Assertions

Prefer asserting on: returned status, database rows, audit rows, emitted outbox events. Avoid asserting log lines.

## Runtime budget

Full integration suite < 3 min. If it grows past that, split by crate and run in parallel jobs.

## Acceptance criteria

- Every repository invariant has a test.
- Outbox restart safety tested.
- No test depends on execution order.

## Related documents

- [database-testing](database-testing.md)
- [chaos-testing](chaos-testing.md)
