# Resilience Strategy

## Purpose

Define the concrete resilience mechanisms (timeouts, retries, breakers, bulkheads, idempotency, leases) and their parameter values.

## Scope

Mechanisms and defaults. Failure catalogue in [failure-handling](failure-handling.md).

## Parameter table

| Mechanism | Default | Applies to | Rationale |
| --- | --- | --- | --- |
| Connect timeout | 3 s | all HTTP clients, DB pool | fail fast on network issues |
| Request timeout | 10 s | provider HTTP | Flagsmith p99 ≪ 10 s |
| Total operation deadline | 45 s | orchestrator command | bounds retries |
| Retry attempts | 3 | idempotent GET/PATCH-with-reconcile | bounded |
| Backoff | 250 ms → 2 s, full jitter | retries | avoid thundering herd |
| Circuit breaker | open after 5 failures/30 s, half-open after 30 s | per provider host | protect provider and self |
| DB pool | min 2, max 10, acquire timeout 5 s | each service | Render instance size |
| DB statement timeout | 5 s (OLTP), 30 s (maintenance) | per role | prevent lock pileups |
| Advisory lock wait | 5 s then requeue | orchestrator per release | avoid head-of-line |
| Lease TTL | 30 s, renew 10 s | outbox claims, jobs | crash recovery |
| Graceful shutdown | 25 s drain | all services | Render kill window |
| Idempotency TTL | 24 h | mutating endpoints | replay protection |

## Bulkheads

| Resource | Limit | Effect when exhausted |
| --- | --- | --- |
| Provider calls | 8 concurrent | queue inside orchestrator, backpressure on outbox |
| Telemetry batch rows | 500 | 413 above |
| Timeline page | 200 events | cursor pagination |
| Email sends | 10/min per org | queued |

## Idempotency chain

```mermaid
flowchart LR
  H[HTTP Idempotency-Key] --> R[(idempotency_keys)]
  R --> C[Command event]
  C --> O[release_operations.operation_key unique]
  O --> P[Provider write with reconciliation]
  P --> V[Verification]
```

Each layer alone is insufficient: the HTTP key stops double-submit, the operation key stops duplicate event processing, reconciliation stops duplicate provider effects after ambiguous timeouts.

## State protection

- Release aggregate writes are serialised by `pg_try_advisory_xact_lock(hashtext(release_id))`.
- Status updates use optimistic concurrency (`WHERE status = $expected`) so a stale handler cannot overwrite.
- Approvals use `FOR UPDATE` on decide; `consumed_at` is set in the same transaction as stage `authorized`.

## Provider-specific resilience (Flagsmith)

| Case | Handling |
| --- | --- |
| 429 | respect `Retry-After`, requeue |
| 5xx | retry with jitter, breaker |
| Timeout | GET reconcile; if desired reached, proceed to verify |
| 404 segment | mark `integration_invalid`, pause releases on that project |
| Auth 401/403 | do not retry; mark integration `invalid_credentials`, notify admin |

## Data resilience

- Every state change is in a single transaction with audit + outbox.
- Backups: Supabase daily + PITR window per plan (see [backup-and-recovery](../06-database/backup-and-recovery.md)); verification date recorded there.
- Restore drill quarterly; documented RTO 60 min.

## Load shedding

When CPU > 85 % for 60 s, Control Plane returns `503` with `Retry-After: 5` for non-GET requests, preserving reads. Telemetry Engine sheds oldest batches only after rejecting new ones (never reorder silently).

## Test obligations

| Mechanism | Test |
| --- | --- |
| Timeout + reconcile | provider returns 504 then 200 on GET → applied once |
| Breaker | 5 failures open; half-open after cooldown |
| Lease recovery | kill worker mid-claim, assert reprocessing |
| Idempotency | same key twice → one row, same response |
| Graceful shutdown | in-flight request completes, new ones refused |

## Dependencies

[retry-strategy](../03-backend/retry-strategy.md), [circuit-breakers](../03-backend/circuit-breakers.md).

## Acceptance criteria

- Parameter values here match the constants in `crates/application::config`.
- Every mechanism in the test table has an automated test.

## Related documents

- [scalability-strategy](scalability-strategy.md)
- [service-level-objectives](../14-operations/service-level-objectives.md)
