# Telemetry Event Contract

## Purpose

Define the canonical event schema, its versioning and the fields ReleaseMind uses.

## Scope

Customer → ReleaseMind telemetry events.

## Schema v1

```json
{
  "event_id": "uuid-v7",
  "event_type": "payment.completed",
  "release_id": "uuid",
  "identity_id": "string (hashed at ingest, never stored)",
  "variant": "control | treatment",
  "feature_key": "release_payment_v2",
  "latency_ms": 276,
  "success": true,
  "occurred_at": "2026-11-29T12:00:00Z",
  "source": "application | synthetic | integration",
  "attributes": { "currency": "USD" }
}
```

## Field rules

| Field | Type | Required | Constraints |
| --- | --- | --- | --- |
| `event_id` | string (uuid) | yes | dedupe key |
| `event_type` | string | yes | `^[a-z][a-z0-9_.]{1,63}$` |
| `release_id` | string (uuid) | no | must match key's project |
| `identity_id` | string | no | ≤ 128 chars; hashed |
| `variant` | enum | no | default `treatment` when release present |
| `feature_key` | string | no | must match the release mapping when present |
| `latency_ms` | integer | no | 0–600 000 |
| `success` | boolean | yes | — |
| `occurred_at` | string (RFC3339) | yes | ±5 min of receipt |
| `source` | enum | no | default `application` |
| `attributes` | object | no | ≤ 32 keys, values scalar, PII keys stripped |

## Versioning

`schema_version` is implicit in v1; a breaking change creates `v2` on a new route (`/api/v2/telemetry/…`). Additive optional fields do not bump.

## Event type conventions

`<domain>.<outcome>`: `payment.completed`, `payment.failed`, `checkout.started`, `api.request` with `success` and `latency_ms`. Domains are free-form but must be stable; the UI groups by prefix.

## Derived semantics

| Metric | Derived from |
| --- | --- |
| Error rate | `success = false` / total |
| Payment failure rate | `event_type = payment.failed` (or `payment.*` with `success=false`) / payment events |
| Latency percentiles | `latency_ms` distribution |
| Exposure | `variant` distribution |

Projects must document which `event_type` maps to their business metric in `projects.settings.business_metric` (e.g. `payment.failed`). Without this mapping, `payment_failure_rate` is `null` and the guardrail reports `unknown`.

## Examples

Minimal valid:

```json
{ "event_id":"018f…","event_type":"api.request","success":true,"occurred_at":"2026-11-29T12:00:00Z" }
```

Full:

```json
{ "event_id":"018f…","event_type":"payment.completed","release_id":"9a1c…","identity_id":"user_42",
  "variant":"treatment","feature_key":"release_payment_v2","latency_ms":276,"success":true,
  "occurred_at":"2026-11-29T12:00:00Z","source":"synthetic","attributes":{"currency":"USD"} }
```

## Compatibility rules

- Consumers ignore unknown fields.
- Missing optional fields do not reject an event.
- `success` is mandatory: an event without it cannot contribute to error rate.

## Testing

Contract fixtures validated against the schema in CI; the Rust `serde` struct and the documented table must match (generated check).

## Dependencies

[telemetry-api](../05-api/telemetry-api.md).

## Acceptance criteria

- Every field documented here exists in code and vice versa.
- PII stripping tested.
- Business metric mapping required for `payment_failure_rate` guardrails.

## Related documents

- [metric-calculation](metric-calculation.md)
- [synthetic-telemetry](synthetic-telemetry.md)
