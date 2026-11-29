# Outbox Schema

## Purpose

Define durable event storage and dead letters.

## Scope

`outbox_events`, `outbox_dead_letters`. Protocol in [transactional-outbox](../02-architecture/transactional-outbox.md).

## outbox_events

```sql
CREATE TABLE outbox_events (
  id              uuid PRIMARY KEY,
  event_type      text NOT NULL,
  schema_version  smallint NOT NULL DEFAULT 1,
  aggregate_type  text NOT NULL CHECK (aggregate_type IN ('organization','project','release','stage','approval','integration','incident')),
  aggregate_id    uuid NOT NULL,
  organization_id uuid NOT NULL REFERENCES organizations(id) ON DELETE RESTRICT,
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
CREATE INDEX idx_outbox_pending ON outbox_events (available_at)
  WHERE dispatched_at IS NULL;
CREATE INDEX idx_outbox_aggregate ON outbox_events (aggregate_type, aggregate_id, created_at);
CREATE INDEX idx_outbox_type_time ON outbox_events (event_type, created_at DESC);
```

## outbox_dead_letters

```sql
CREATE TABLE outbox_dead_letters (
  id                uuid PRIMARY KEY,
  original_event_id uuid NOT NULL,
  event_type        text NOT NULL,
  organization_id   uuid NOT NULL,
  payload           jsonb NOT NULL,
  attempts          smallint NOT NULL,
  last_error        text NOT NULL,
  moved_at          timestamptz NOT NULL DEFAULT now(),
  replayed_at       timestamptz,
  replay_count      smallint NOT NULL DEFAULT 0
);
CREATE INDEX idx_dead_letters_time ON outbox_dead_letters (moved_at DESC);
```

## Payload constraints

| Constraint | Value |
| --- | --- |
| Max payload size | 64 KiB (enforced by application; DB `CHECK (pg_column_size(payload) <= 70000)`) |
| Required keys | `event_id` implied by row `id`; payload holds domain fields only |
| No secrets | provider tokens never in payloads |

## Access patterns

| Query | Index |
| --- | --- |
| Pending batch claim | `idx_outbox_pending` (partial) |
| Aggregate replay / debugging | `idx_outbox_aggregate` |
| Event-type analysis | `idx_outbox_type_time` |

## Retention

- Dispatched rows: 14 days, purged in 10 000-row batches.
- Dead letters: 90 days, never auto-purged without an operator export.

## Security considerations

- Payloads may contain release names and metrics; RLS scoped.
- `claimed_by` is a service instance identifier, never a user.
- Dead letters excluded from tenant-facing APIs except for admins via ops tooling.

## Testing considerations

- Claim with `SKIP LOCKED` under two consumers yields disjoint sets.
- Payload size CHECK rejects oversized events.
- Purge never removes undispatched rows.

## Acceptance criteria

- Crash between commit and dispatch loses no event.
- Dead-letter promotion is atomic with the originating failure record.
- Every aggregate type listed is actually emitted.

## Related documents

- [background-jobs-schema](background-jobs-schema.md)
- [event-driven-architecture](../02-architecture/event-driven-architecture.md)
