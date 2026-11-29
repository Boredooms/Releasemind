# Release Recovery

## Purpose

Define how the system converges when an operation is interrupted, ambiguous or partially applied.

## Scope

Recovery mechanics. Failure catalogue in [failure-handling](../02-architecture/failure-handling.md).

## The core problem

A provider write may have:

1. not happened,
2. happened fully,
3. happened partially (unlikely with a single-field update, but possible with full-document PUT).

The database may or may not record it. Recovery must determine reality before acting.

## Operation states

| State | Meaning | Recovery action |
| --- | --- | --- |
| `in_flight`, lease valid | worker is handling it | wait |
| `in_flight`, lease expired | worker died | reconcile |
| `applied` + `verified_at` | done | none |
| `failed` (retryable) | known failure | retry per policy |
| `orphaned` | provider may have changed; DB unaware | reconcile then repair |
| `no_op` | already at desired before write | none |

## Recovery procedure (repair_operations job)

```mermaid
flowchart TD
  A[Find in_flight older than 2x lease] --> B[Read provider state]
  B --> C{observed == desired?}
  C -->|yes| D[Mark applied with verified_at, stage active]
  C -->|no| E{provider reachable?}
  E -->|no| F[Leave in_flight, retry later, alert after 15m]
  E -->|yes| G[Mark failed, retry apply up to 3, else pause]
```

Ordering rule: **read → decide → write**. Never write before reading in a recovery path.

## Scenarios

### S1 Worker crash after write, before commit

- Provider shows desired; DB shows `in_flight`.
- Recovery: verify read-back, mark `applied`, set stage `active`, audit `recovery.reconciled`.
- User impact: stage appears active a few minutes later.

### S2 Worker crash before write

- Provider shows old state; DB `in_flight`.
- Recovery: retry apply once; verify.

### S3 DB commit failed after provider success

- Same as S1, plus the audit row is missing. Recovery writes a synthetic audit entry with `actor_type = system` and action `recovery.reconciled`, referencing the operation id.

### S4 Provider partially applied (full PUT lost a condition)

- Verification detects `conditions_preserved = false`.
- Recovery must **restore from the pre-write snapshot** stored in `release_operations.desired_state.pre_write`, then re-verify. This is the only case where the system writes a snapshot back.

### S5 Approval consumed, transition failed

- Approval stays consumed.
- The operation retries with the same `operation_key`; no new approval required for the same intent.
- If the target percentage changes, a new approval is required.

### S6 Outbox event lost

- Outbox rows are durable; "lost" means dead-lettered.
- Operator replays from `outbox_dead_letters`; replay is idempotent by `operation_key`.

### S7 Redis down mid-lock

- Advisory lock is Postgres-based for releases; no stale Redis lock can block a release permanently (TTL 15 s maximum).

## Alerting

| Condition | Alert |
| --- | --- |
| `in_flight` > 10 min | warning |
| Orphaned operations > 0 for 10 min | page |
| Reconciliation mismatch after repair | page with provider link |
| Provider unreachable during repair | page |

## Operator actions

| Situation | Action |
| --- | --- |
| Provider state correct, DB wrong | "Reconcile now" (recovery job) |
| Provider state wrong, DB correct | normal apply retry, requires approval if stage protected |
| Both wrong | manual provider fix, then reconcile |
| Unknown | pause release, inspect, then reconcile |

The UI exposes "Reconcile" on the release detail for `release:advance` holders and records the actor.

## Testing

Chaos tests:
1. Kill orchestrator during apply → converges to `active`.
2. Return 504 then 200 on read → converges with one write.
3. Drop a condition via fault injection → restored from snapshot.
4. Kill maintenance worker → recovery on restart.

## Dependencies

[idempotency](../03-backend/idempotency.md).

## Acceptance criteria

- No recovery path writes before reading.
- Every recovery writes an audit row.
- Convergence within 15 minutes of a crash (measured).

## Related documents

- [release-reconciliation](release-reconciliation.md)
- [chaos-testing](../11-testing/chaos-testing.md)
