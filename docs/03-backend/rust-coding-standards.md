# Rust Coding Standards

## Purpose

Set binding conventions for Rust code so that a reviewer or agent produces consistent, safe, testable implementations.

## Scope

All crates. Layout of crates in [crate-architecture](crate-architecture.md).

## Naming

| Item | Convention | Example |
| --- | --- | --- |
| Module | `snake_case`, singular responsibility | `rollout_planner` |
| Type | `PascalCase` noun | `RolloutStage` |
| Function | `snake_case` verb phrase | `advance_to_stage` |
| Trait | capability noun or `-er` | `FlagProvider`, `Clock` |
| Constant | `SCREAMING_SNAKE_CASE` | `MAX_STAGE_PERCENTAGE` |
| Error enum | `<Area>Error` | `TransitionError` |

## Module layout (per crate)

```text
src/
  lib.rs            # public API, re-exports, crate docs
  model/            # types owned by this crate
  service/          # use cases (application only)
  repo/             # SQL (persistence only)
  error.rs
  config.rs         # if crate owns config
```

## Type discipline

- Newtypes for identifiers: `ReleaseId(Uuid)`, `OrganizationId(Uuid)`. Never pass raw `Uuid` across layers.
- Enums over strings for all closed sets; `#[serde(rename_all = "snake_case")]` and `sqlx::Type` with explicit DB values.
- Money/percentage: percentages are `u8` (0–100); rates are `f64` only at the metric boundary, otherwise `Decimal`/basis points integer.
- Timestamps: `DateTime<Utc>`; never `NaiveDateTime`.
- Duration in config parsed from strings (`"10s"`), not raw integers.

## Error handling

- Library crates return typed `thiserror` enums; `anyhow` only in `main`.
- Every error variant maps to an API code (see [error-handling](error-handling.md)).
- `?` propagation is mandatory; no `match` that logs and continues silently.
- Panics only for invariant violations in tests and for `unreachable!` with a comment.

## Async discipline

- No blocking work on the runtime: use `tokio::task::spawn_blocking` for CPU-heavy hashing/parsing above 1 ms.
- Every external await is bounded by `tokio::time::timeout`.
- Never hold a `MutexGuard` across an `.await` (`parking_lot` for sync state, `tokio::sync` for async).
- Cancellation safety: document it for any select-loop future.

## SQL discipline

- `sqlx::query!` / `query_as!` when the DB is available at build; otherwise `query_as` with `FromRow`.
- No string concatenation of SQL values; only `query_builder` for dynamic filters with bound params.
- Every tenant query takes `OrganizationScope`.
- Transactions explicit: `let mut tx = pool.begin().await?; … tx.commit().await?;`

## Logging and tracing

- `tracing` spans with `#[instrument(skip_all, fields(release_id = %id))]`.
- Log fields, never interpolated secrets; use `redact()` helper for tokens.
- Levels: `error` = actionable failure, `warn` = degraded, `info` = state transitions, `debug` = dev detail, `trace` = noise.

## Testing conventions

- Test names describe behaviour: `advance_without_approval_is_rejected`.
- Arrange/Act/Assert with blank-line separation, no comment noise.
- Property tests for the state machine and guardrail comparator.
- Snapshots (`insta`) for API error bodies and event payloads.

## Documentation comments

- `//!` crate-level summary with one usage example.
- `///` on public items; document errors in `# Errors` and panics in `# Panics`.

## Clippy policy

`-D warnings` with these allows justified in `clippy.toml` only: none by default. Common fixes preferred over allows. `#[allow]` requires a comment stating why and a linked issue.

## Review checklist

- [ ] Newtype identifiers at boundaries.
- [ ] Typed errors, no `anyhow` leakage.
- [ ] Timeouts on all I/O.
- [ ] Tenant scope on all queries.
- [ ] Audit + outbox written with state change.
- [ ] Tests for happy path, each error variant, and idempotent replay.

## Dependencies

[rust-workspace](rust-workspace.md).

## Acceptance criteria

- `cargo clippy -D warnings` and `cargo fmt --check` pass.
- Reviewer checklist applied on every PR (recorded in PR template).

## Related documents

- [error-handling](error-handling.md)
- [concurrency-model](concurrency-model.md)
