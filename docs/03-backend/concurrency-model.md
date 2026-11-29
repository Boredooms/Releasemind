# Concurrency Model

## Purpose

Define how concurrent commands, workers and provider operations are serialised to guarantee one effective transition per authorisation.

## Scope

Locking, optimistic concurrency, advisory locks, in-process primitives.

## Layers of protection

```mermaid
flowchart TD
  A[HTTP command] --> B[Optimistic status guard UPDATE ... WHERE status = expected]
  B --> C[Transactional advisory lock per release]
  C --> D[Approval row FOR UPDATE]
  D --> E[Unique operation_key in release_operations]
  E --> F[Provider write with reconcile]
```

| Layer | Protects against | Scope |
| --- | --- | --- |
| Optimistic guard | lost update from stale handlers | row |
| Advisory lock | two commands on the same release | transaction |
| `FOR UPDATE` | two approvers | row |
| Unique `operation_key` | duplicate event processing | operation |
| Reconcile | duplicate provider effect after timeout | external |

## Advisory lock usage

```sql
SELECT pg_try_advisory_xact_lock(hashtext($release_id::text));
-- false → release the outbox row with next_attempt_at = now() + 5s
```

- Transaction-scoped so a crash releases automatically.
- Never nest locks across releases (deadlock risk). If a flow needs two releases, it must not (by design).
- Maintenance per-release work uses the same key so it cannot interleave with commands.

## Optimistic concurrency

All release status updates use:

```sql
UPDATE releases SET status = $new, updated_at = now()
WHERE id = $id AND organization_id = $org AND status = $expected;
```

0 rows affected → `TransitionError::Stale` → reload and re-evaluate once; still stale → `409 release.concurrent_modification`.

## In-process concurrency

| Concern | Primitive |
| --- | --- |
| Provider call limit | `tokio::sync::Semaphore(8)` |
| JWKS refresh | single-flight `tokio::sync::OnceCell` + in-flight flag |
| Config | immutable `Arc<Config>` |
| Metrics/counters | atomics |
| Test doubles | `parking_lot::Mutex` (never across await) |

## Worker concurrency

- Job loop processes up to 4 items concurrently via `futures::stream::buffer_unordered(4)`.
- Each item has its own pool connection and transaction.
- Outbox consumer per service defaults to concurrency 4; the aggregate lock serialises per release anyway.

## Deadlock avoidance

Rules:

1. Always acquire in the same order: release row → approval row → operation row.
2. All DB access uses short transactions (< 5 s statement timeout).
3. No external HTTP call inside an open transaction. Provider calls happen outside, with the operation row pre-inserted and committed.

Point 3 is essential: it prevents a slow provider from holding row locks and is why the orchestrator uses an `in_flight` operation record.

## Race scenarios and outcomes

| Race | Result |
| --- | --- |
| Two `advance` commands | one wins lock; second sees stage already `active` at next stage → `NoOp` |
| Approve and expire simultaneously | `FOR UPDATE` serialises; later one sees `status != pending` → 409 |
| Approve and reject | first wins; second `409 approval.already_decided` |
| Advance while drift pause arrives | lock serialises; pause checked before apply; if paused, advance rejected |
| Rollback during apply | rollback waits; after apply completes, rollback proceeds with fresh verification |

## Testing

- Property test: random sequence of commands never yields two consecutive applied transitions without a decision.
- Concurrency test: 20 parallel `advance` calls → exactly one provider write.
- Deadlock test: 50 releases advancing in parallel, no timeouts.

## Dependencies

[release-orchestrator-service](release-orchestrator-service.md).

## Acceptance criteria

- Provider calls never occur inside an open transaction (asserted by code review + integration test counting open transactions during a provider call).
- Concurrent advance test passes with one write.
- No `SELECT ... FOR UPDATE` without an index-backed predicate.

## Related documents

- [idempotency](idempotency.md)
- [resilience-strategy](../02-architecture/resilience-strategy.md)
