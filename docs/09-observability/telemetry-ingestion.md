# Telemetry Ingestion

## Purpose

Specify the ingest path: authentication, validation, dedupe, attribution and enqueue for aggregation.

## Scope

`POST /telemetry/events` and `/batches`. Contract in [telemetry-api](../05-api/telemetry-api.md).

## Pipeline

```mermaid
flowchart LR
  A[Request] --> B[API key auth]
  B --> C[Rate limit]
  C --> D[Schema validate]
  D --> E[Dedupe event_id]
  E --> F[Hash identity]
  F --> G[Attribute release/stage]
  G --> H[Insert events]
  H --> I[Update counters]
  I --> J[202 accepted]
```

## Steps

| Step | Rule | Failure |
| --- | --- | --- |
| Auth | key hash match, project active | 401/403 |
| Rate limit | 600/min per key | 429 |
| Size | ≤ 8 KiB/event, ≤ 1 MiB/batch, ≤ 500 events | 413 |
| Schema | required fields, types, timestamp ±5 min | per-event reject |
| Dedupe | `telemetry_event_ids` insert first | count as duplicate |
| Identity | `sha256(org_salt || identity_id)` | store hash only |
| Attribution | resolve release by id + project; resolve stage by active stage at `occurred_at` | unattributed |
| Insert | `COPY`-style multi-row | 503 on DB failure |
| Counters | increment window row (upsert) | recomputed at close |

## Accepted/rejected accounting

Every batch response reports `accepted`, `rejected`, `duplicates` and per-index errors. Silent drops are forbidden: rejected events must be visible to the sender.

## Attribution detail

| Situation | Behaviour |
| --- | --- |
| `release_id` present and belongs to key's project | attributed, stage resolved |
| `release_id` present but other project | rejected `telemetry.key_scope` |
| `release_id` absent | stored unattributed (`unattributed=true`) |
| Stage ambiguous (two windows) | resolve by `occurred_at` against stage windows; if none, attribute to release only |

## PII rejection

Keys matching `email`, `phone`, `ssn`, `card`, `iban`, `address` in `attributes` are stripped and counted in `stripped_fields`. The event is still accepted (attributes are optional metadata).

## Idempotency

Client generates `event_id` (UUIDv7). Retries with the same id are duplicates, counted not errored. This makes SDK retry safe.

## Backpressure

`429` when the token bucket empties; `503` when the DB is slow (> 200 ms p95 over 30 s). No in-memory buffering beyond the current request: buffering would create data loss on restart.

## Testing

| Test | Expectation |
| --- | --- |
| 500 valid events | accepted 500, p95 < 300 ms |
| Duplicate ids | duplicates counted, rows unchanged |
| Stale timestamp | rejected |
| Wrong project release | 403 |
| PII attributes | stripped and counted |

## Dependencies

[telemetry-engine-service](../03-backend/telemetry-engine-service.md).

## Acceptance criteria

- No silent drops.
- Hash-only identity.
- Duplicate-safe by design.

## Related documents

- [telemetry-event-contract](telemetry-event-contract.md)
- [event-attribution](event-attribution.md)
