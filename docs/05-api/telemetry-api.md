# Telemetry API

## Purpose

Define ingestion and query contracts for production telemetry.

## Scope

`/api/v1/telemetry/*` and release telemetry reads. Metrics math in [metric-calculation](../09-observability/metric-calculation.md).

## POST /api/v1/telemetry/events

Auth: API key (`Authorization: Bearer rm_tel_…`). Rate: 600/min per key.

Request:

```json
{
  "event_id": "018f3b3e-6a1c-7c9e-9c0a-2a1b3c4d5e6f",
  "event_type": "payment.completed",
  "release_id": "9a1c…",
  "identity_id": "user_0042",
  "variant": "treatment",
  "feature_key": "release_payment_v2",
  "latency_ms": 276,
  "success": true,
  "occurred_at": "2026-11-29T12:00:00Z",
  "source": "application",
  "attributes": { "currency": "USD" }
}
```

| Field | Required | Rules |
| --- | --- | --- |
| `event_id` | yes | UUIDv7, client-generated, dedupe key |
| `event_type` | yes | ≤ 64 chars, `^[a-z][a-z0-9_.]*$` |
| `release_id` | no | if absent → unattributed |
| `identity_id` | no | hashed at ingest; never stored raw |
| `variant` | no | `control` \| `treatment`; default `treatment` when release present |
| `feature_key` | no | must match the release's mapped feature |
| `latency_ms` | no | 0–600000 |
| `success` | yes | boolean |
| `occurred_at` | yes | within ±5 min |
| `source` | no | `application` \| `synthetic` \| `integration`; default `application` |

Response `202`:

```json
{ "accepted": 1, "rejected": 0, "duplicates": 0 }
```

Errors: `401 telemetry.invalid_key`, `403 telemetry.key_scope`, `422 telemetry.invalid_schema`, `413 payload.too_large`, `429 rate_limited`.

## POST /api/v1/telemetry/batches

Request: `{ "events": [ … ] }`, 1–500 events, ≤ 1 MiB.

Response `202`:

```json
{ "accepted": 498, "rejected": 2, "duplicates": 3,
  "errors": [ { "index": 17, "code": "telemetry.stale_event" }, { "index": 402, "code": "telemetry.invalid_latency" } ] }
```

Behaviour: > 50 % invalid → `422` with per-index errors and nothing accepted.

## GET /api/v1/releases/{id}/telemetry

Auth: JWT, `release:read`. Query: `range=30m|1h|6h|stage`, `compare=true`.

```json
{
  "release_id": "…",
  "stage_id": "…",
  "attribution": "identity",
  "windows": [
    { "window_start": "2026-11-29T11:55:00Z", "window_end": "2026-11-29T12:00:00Z",
      "count_total": 1000, "count_success": 992, "error_rate": 0.8,
      "payment_failure_rate": 0.8, "p50_latency_ms": 180, "p95_latency_ms": 280,
      "p99_latency_ms": 410, "treatment_count": 1000, "control_count": 0,
      "sufficient": true, "decision": "pass", "source": "synthetic" }
  ],
  "thresholds": { "max_payment_failure_rate": 1.5, "max_error_rate": 2.0, "max_p95_latency_ms": 500, "minimum_sample_count": 100 },
  "next_cursor": null
}
```

Rules: windows with `count_total = 0` are included with `decision: null` so gaps are visible; source reflects the dominant source in the window and is `mixed` if both appear.

## GET /api/v1/releases/{id}/health

```json
{ "release_id": "…", "stage": 2, "exposure": 10, "health": "healthy",
  "checks_passed": 4, "checks_total": 4, "last_window_end": "2026-11-29T12:00:00Z",
  "stale": false, "source": "synthetic" }
```

`health` values: `healthy` | `degraded` | `critical` | `unknown`. `unknown` when no sufficient window exists.

## Internal: POST /internal/windows/close

HMAC-signed; body `{ "release_id"?, "window_start"? }`. Used by maintenance and tests. Returns counts.

## Dependencies

[telemetry-engine-service](../03-backend/telemetry-engine-service.md).

## Acceptance criteria

- Duplicate `event_id` increments `duplicates` and stores once.
- Raw identity never persisted.
- `unknown` health when insufficient samples.
- Response time ≤ 300 ms for 500 events.

## Related documents

- [telemetry-ingestion](../09-observability/telemetry-ingestion.md)
- [sample-sufficiency](../09-observability/sample-sufficiency.md)
