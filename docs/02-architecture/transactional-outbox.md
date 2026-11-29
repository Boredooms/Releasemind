# Transactional Outbox

## Purpose

Specify the durable event delivery mechanism that replaces a message broker, including schema, claim protocol, retry, ordering and recovery.

## Scope

`outbox_events` and `outbox_dead_letters`. Related: [ADR-009](../adr/adr-009-postgresql-transactional-outbox.md).

## Why

| Requirement | Broker | Outbox |
| --- | --- | --- |
| Atomic with DB transaction | needs 2PC / saga | ✅ same transaction |
| Extra infrastructure | yes | none |
| Ordering per aggregate | per partition | ✅ per advisory lock |
| Throughput at demo scale (< 100 ev/s) | overkill | ✅ sufficient |
| Operational complexity | high | low |

## Schema

```sql
CREATE TABLE outbox_events (
  id              uuid PRIMARY KEY,
  event_type      text NOT NULL,
  schema_version  smallint NOT NULL DEFAULT 1,
  aggregate_type  text NOT NULL,
  aggregate_id    uuid NOT NULL,
  organization_id uuid NOT NULL REFERENCES organizations(id),
  payload         jsonb NOT NULL,
  headers         jsonb NOT NULL DEFAULT '{}'::jsonb,
  correlation_id  uuid NOT NULL,
  causation_id    uuid,
  created_at      timestamptz NOT NULL DEFAULT now(),
  available_at    timestamptz NOT NULL DEFAULT now(),
  attempts        smallint NOT NULL DEFAULT 0,
  last_error      text,
  claimed_by      text,
  claimed_until   timestamptz,
  dispatched_at   timestamptz
);
CREATE INDEX outbox_pending_idx
  ON outbox_events (available_at)
  WHERE dispatched_at IS NULL;
CREATE INDEX outbox_aggregate_idx
  ON outbox_events (aggregate_type, aggregate_id, created_at);
```

Dead letters:

```sql
CREATE TABLE outbox_dead_letters (
  id uuid PRIMARY KEY,
  original_event_id uuid NOT NULL,
  event_type text NOT NULL,
  payload jsonb NOT NULL,
  attempts smallint NOT NULL,
  last_error text NOT NULL,
  moved_at timestamptz NOT NULL DEFAULT now()
);
```

## Claim protocol

```sql
WITH claimable AS (
  SELECT id FROM outbox_events
  WHERE dispatched_at IS NULL
    AND available_at <= now()
    AND (claimed_until IS NULL OR claimed_until < now())
  ORDER BY available_at, id
  LIMIT $1
  FOR UPDATE SKIP LOCKED
)
UPDATE outbox_events o
SET claimed_by = $2, claimed_until = now() + interval '30 seconds', attempts = o.attempts + 1
FROM claimable c WHERE o.id = c.id
RETURNING o.*;
```

Then, inside the handler transaction:

1. Acquire `pg_try_advisory_xact_lock(hashtext(aggregate_id::text))`.
2. Re-check `dispatched_at IS NULL`.
3. Execute the effect.
4. Write resulting rows, audit, next outbox rows.
5. `UPDATE outbox_events SET dispatched_at = now(), claimed_by = NULL WHERE id = $1`.

If the handler fails: rollback, set `last_error`, `available_at = now() + backoff(attempts)`, clear claim.

## Backoff

`delay = min(cap, base * 2^(attempts-1)) * (0.5 + rand*0.5)` with `base = 1s`, `cap = 60s`. At `attempts > 10`, move to dead letters in the same transaction as the failure record.

## Ordering

- Per aggregate guaranteed by the advisory lock plus `ORDER BY available_at, id`.
- Cross-aggregate order is not guaranteed and must never be relied upon. Handlers MUST tolerate out-of-order events by re-reading state.

## Retention

Dispatched rows retained 14 days for replay/debug, then purged by maintenance worker in batches of 10 000. Dead letters retained 90 days and never auto-purged without an ops export.

## Operational signals

| Metric | Alert |
| --- | --- |
| `outbox_lag_seconds` (now − oldest undispatched) | > 60 s warning, > 300 s page |
| `outbox_dead_letters_total` | any increase |
| `outbox_attempts_p95` | > 3 |

## Migration to a broker

If throughput exceeds ~1 000 events/s sustained, add a relay that publishes to a broker while keeping the outbox as the durable log. Trigger and constraints in [scalability-strategy](scalability-strategy.md). No producer changes required — that is the point of the pattern.

## Dependencies

[database-overview](../06-database/database-overview.md).

## Acceptance criteria

- Crash between commit and dispatch loses nothing (test: kill consumer after claim).
- Replaying all events is idempotent.
- Dead-letter promotion is atomic with the failure record.

## Related documents

- [outbox-schema](../06-database/outbox-schema.md)
- [background-processing](../03-backend/background-processing.md)
- [failover test scenarios](../11-testing/chaos-testing.md)
