# Telemetry Schema

## Purpose

Define raw event storage and windowed aggregates, including partitioning readiness and identity hashing.

## Scope

`telemetry_events`, `telemetry_windows`.

## telemetry_events

```sql
CREATE TABLE telemetry_events (
  event_id        uuid NOT NULL,
  organization_id uuid NOT NULL,
  project_id      uuid NOT NULL,
  release_id      uuid,
  stage_id        uuid,
  event_type      text NOT NULL CHECK (length(event_type) <= 64),
  identity_hash   text,             -- sha256(org_salt || identity_id)
  variant         text CHECK (variant IN ('control','treatment','none')),
  feature_key     text,
  latency_ms      integer CHECK (latency_ms BETWEEN 0 AND 600000),
  success         boolean NOT NULL,
  source          text NOT NULL DEFAULT 'application'
                    CHECK (source IN ('application','synthetic','integration')),
  attributes      jsonb,
  occurred_at     timestamptz NOT NULL,
  received_at     timestamptz NOT NULL DEFAULT now(),
  unattributed    boolean NOT NULL DEFAULT false,
  PRIMARY KEY (occurred_at, event_id)
) PARTITION BY RANGE (occurred_at);

CREATE TABLE telemetry_events_default PARTITION OF telemetry_events DEFAULT;
```

Partitioning by `occurred_at` is declared from the start (a single default partition is sufficient until volume demands monthly partitions), so converting later requires no rewrite of the primary key.

Indexes on the partitioned parent:

```sql
CREATE INDEX idx_te_release_time ON telemetry_events (organization_id, release_id, occurred_at DESC);
CREATE INDEX idx_te_type_time ON telemetry_events (organization_id, event_type, occurred_at DESC);
```

Primary key includes `occurred_at` because Postgres requires the partition key in a unique constraint. Application-level dedupe uses `event_id` within the ingest transaction window; a global unique `event_id` is enforced by a separate table:

```sql
CREATE TABLE telemetry_event_ids (
  event_id uuid PRIMARY KEY,
  occurred_at timestamptz NOT NULL
);
```

(the ingest inserts here first with `ON CONFLICT DO NOTHING`; zero rows → duplicate).

## telemetry_windows

```sql
CREATE TABLE telemetry_windows (
  id                    uuid PRIMARY KEY,
  organization_id       uuid NOT NULL,
  release_id            uuid NOT NULL REFERENCES releases(id) ON DELETE CASCADE,
  stage_id              uuid NOT NULL REFERENCES rollout_stages(id) ON DELETE CASCADE,
  window_start          timestamptz NOT NULL,
  window_end            timestamptz NOT NULL,
  count_total           integer NOT NULL DEFAULT 0,
  count_success         integer NOT NULL DEFAULT 0,
  treatment_count       integer NOT NULL DEFAULT 0,
  control_count         integer NOT NULL DEFAULT 0,
  error_rate            numeric(6,4),
  payment_failure_rate  numeric(6,4),
  p50_latency_ms        integer,
  p95_latency_ms        integer,
  p99_latency_ms        integer,
  unique_identities     integer,
  sufficient            boolean NOT NULL DEFAULT false,
  decision              text CHECK (decision IN ('pass','block','unknown')),
  source                text NOT NULL DEFAULT 'application'
                          CHECK (source IN ('application','synthetic','mixed')),
  computed_at           timestamptz NOT NULL DEFAULT now(),
  UNIQUE (release_id, stage_id, window_start),
  CHECK (window_end > window_start)
);
CREATE INDEX idx_tw_release ON telemetry_windows (release_id, window_start DESC);
CREATE INDEX idx_tw_undecided ON telemetry_windows (release_id)
  WHERE decision IS NULL;
```

## Access patterns

| Query | Path |
| --- | --- |
| Events for a window | partition pruning on `occurred_at` + `idx_te_release_time` |
| Duplicate detection | `telemetry_event_ids` PK |
| Windows for charts | `idx_tw_release` |
| Undecided windows (orchestrator) | `idx_tw_undecided` |

## Retention

- `telemetry_events`: 30 days → detached partition dropped (or `DELETE` in batches before partitioning is active).
- `telemetry_event_ids`: 35 days (slightly longer than events to cover late duplicates).
- `telemetry_windows`: 180 days; decisions and audit retained longer.

## Security considerations

- No raw identity stored; `identity_hash` uses an organisation salt held in env, so hashes are not comparable across tenants.
- `attributes` must not contain PII; the ingest rejects keys matching `email|phone|ssn|card` patterns.
- RLS applies to both tables.

## Testing considerations

- Duplicate `event_id` counted once.
- Window recomputation is idempotent (same inputs → identical row values).
- Percentiles computed at close from events; a recompute test compares with stored values.
- Partition pruning verified by EXPLAIN for a 5-minute range query.

## Acceptance criteria

- No raw identity in any column.
- Windows have a unique `(release, stage, window_start)`.
- Retention job drops data without table bloat (verify with `pg_total_relation_size`).

## Related documents

- [metric-calculation](../09-observability/metric-calculation.md)
- [aggregation-windows](../09-observability/aggregation-windows.md)
