# Telemetry Engine Service

## Purpose

Specify telemetry ingestion, validation, attribution, aggregation and health summarisation.

## Scope

`services/telemetry-engine`. Contracts in [telemetry-event-contract](../09-observability/telemetry-event-contract.md), math in [metric-calculation](../09-observability/metric-calculation.md).

## Responsibility

Accept events from customer applications, validate and attribute them, maintain windowed aggregates, and expose release health. It never decides pass/block.

## Routes

| Route | Auth | Purpose |
| --- | --- | --- |
| `POST /api/v1/telemetry/events` | API key | single event |
| `POST /api/v1/telemetry/batches` | API key | 1..500 events |
| `GET /api/v1/releases/{id}/telemetry` | JWT (proxied by control-plane) | windows |
| `GET /api/v1/releases/{id}/health` | JWT (proxied) | health summary |
| `POST /internal/windows/close` | internal HMAC | force close (tests, admin) |
| `GET /health/live`, `/health/ready` | none | probes |

## Event validation

| Check | Rule | Reject code |
| --- | --- | --- |
| Schema | required fields present, types correct | `telemetry.invalid_schema` |
| Timestamp | within ±5 min of now | `telemetry.stale_event` |
| Latency | 0 ≤ latency_ms ≤ 600 000 | `telemetry.invalid_latency` |
| Outcome | `success` boolean required | `telemetry.invalid_schema` |
| Release | must exist and belong to the key's project | `telemetry.unknown_release` (stored unattributed) |
| Variant | `control` \| `treatment` \| `none` | `telemetry.invalid_variant` |
| Event size | ≤ 8 KiB | `413` |

Partial success: batch returns `202 { "accepted": n, "rejected": m, "errors": [...] }`; a rejected event never fails the batch unless > 50 % are invalid (`422`).

## Attribution

```text
attribution_level:
  release     – release_id + variant present
  project     – project only
  unattributed – neither
```

- `identity_id` is hashed at ingest: `sha256(org_salt || identity_id)` → `identity_hash`.
- Only `release`-level events with `variant=treatment` count toward treatment metrics; `control` counts toward control metrics.
- Unattributed events never affect a decision; they are visible as "application-wide" only.

## Aggregation

Windows are aligned to the release's `window_seconds` (default 300 s) from stage start.

| Aggregate | Computation |
| --- | --- |
| `count_total` | rows in window |
| `count_success` | `success = true` |
| `error_rate` | `(count_total − count_success) / count_total` |
| `payment_failure_rate` | `outcome = payment_failed` / total payment events |
| `p50/p95/p99_latency_ms` | nearest-rank percentile over sorted latencies |
| `unique_identities` | `count(distinct identity_hash)` |
| `exposure_ratio` | `treatment_count / (treatment_count + control_count)` |

Implementation: incremental counters updated on ingest for counts; percentiles computed at window close from stored latencies (indexed). Recomputation is idempotent and overwrites the window row.

## Window lifecycle

```mermaid
stateDiagram-v2
    [*] --> Open
    Open --> Closing: window_end reached or forced
    Closing --> Closed: aggregates written
    Closed --> Emitted: outbox telemetry.window.completed
    Emitted --> [*]
```

Leader-locked closer runs every 10 s, closes windows whose `window_end <= now()`, writes `telemetry_windows`, emits events. Duplicate close is a no-op via unique `(release_id, stage_id, window_start)`.

## Sample sufficiency

`sufficient = count_total >= policy.minimum_sample_count`. If insufficient, the emitted event still fires but the orchestrator's decision will be `UNKNOWN`. The engine includes `sufficient: false` explicitly so the UI can explain.

## Storage and retention

- `telemetry_events`: raw rows, 30 days, partition-ready (see [scalability-strategy](../02-architecture/scalability-strategy.md)).
- `telemetry_windows`: 180 days.
- Latency arrays are not stored raw beyond events; percentiles computed from events at close.

## Performance

| Concern | Approach |
| --- | --- |
| Batch insert | `COPY`-style multi-row insert via `QueryBuilder`, chunked 100 |
| Dedupe | `ON CONFLICT (event_id) DO NOTHING`, count conflicts as duplicates |
| Hot path indexes | `(organization_id, release_id, occurred_at)` |
| Backpressure | `429` when Redis token bucket empties |

## Security

- API key verification: SHA-256 of presented key compared to stored hash; prefix shown in UI.
- Keys are project-scoped; a key cannot write to another project's release (`403 telemetry.key_scope`).
- No raw identity stored; no PII fields accepted (unknown fields dropped).
- Rate limit per key and per organisation.

## Degraded modes

| Condition | Behaviour |
| --- | --- |
| Redis down | in-process token bucket; readiness `degraded` |
| DB slow | reject with 503 rather than buffer unbounded |
| Window closer down | windows close late; no data loss |

## Dependencies

[telemetry-ingestion](../09-observability/telemetry-ingestion.md).

## Acceptance criteria

- 500-event batch p95 ≤ 300 ms.
- Duplicate `event_id` produces no double counting.
- Percentile math matches the reference implementation within ±1 ms.
- `UNKNOWN` reachable when events are insufficient.

## Related documents

- [latency-percentiles](../09-observability/latency-percentiles.md)
- [synthetic-telemetry](../09-observability/synthetic-telemetry.md)
- [telemetry-api](../05-api/telemetry-api.md)
