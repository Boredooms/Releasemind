# Service Communication

## Purpose

Specify how services talk: event envelope, internal HTTP contract, authentication, timeouts and delivery guarantees.

## Scope

Transport-level contracts. Business events in [event-driven-architecture](event-driven-architecture.md).

## Communication styles

| Style | Used for | Guarantee |
| --- | --- | --- |
| Browser → Control Plane (HTTPS/JSON) | all user actions | request/response |
| Outbox event (PostgreSQL) | state propagation, orchestration | at-least-once, ordered per aggregate |
| Internal HTTP (service-to-service) | synchronous queries requiring freshness (e.g. orchestrator asking telemetry for a window) | at-most-once, no retry on non-idempotent |
| Provider HTTPS | Flagsmith, GitHub, Clerk JWKS, Resend | timeout + bounded retry |
| Redis | locks, rate limits, cache | best effort |

## Event envelope

```json
{
  "event_id": "018f3b3e-6a1c-7c9e-9c0a-2a1b3c4d5e6f",
  "event_type": "rollout.stage.authorized",
  "schema_version": 1,
  "occurred_at": "2026-11-29T12:00:00Z",
  "organization_id": "1f0c...",
  "aggregate_type": "release",
  "aggregate_id": "b2d1...",
  "correlation_id": "9a7e...",
  "causation_id": "3c2b...",
  "actor": { "type": "user", "id": "user_..." },
  "payload": { }
}
```

Rules:

- `event_id` is UUIDv7 and is the dedupe key.
- `aggregate_id` determines ordering; consumers process a given aggregate serially.
- `schema_version` increments only for breaking payload changes; additive fields do not bump it.
- Unknown fields MUST be ignored; unknown `event_type` MUST be logged and skipped, not retried forever.

## Internal HTTP contract

- Base URL from env (`CONTROL_PLANE_URL`, `TELEMETRY_ENGINE_URL`).
- Header `X-Internal-Auth: HMAC-SHA256(secret, timestamp + body)` plus `X-Internal-Timestamp` (rejected if skew > 60 s) — replay-safe without sharing a static bearer token.
- Response envelope identical to the public API (see [api-errors](../05-api/api-errors.md)).
- Timeout 5 s; one retry only for `GET`.

## Ordering and concurrency

```mermaid
sequenceDiagram
  participant P as Producer
  participant O as outbox_events
  participant C as Consumer
  P->>O: insert (same txn as state change)
  C->>O: claim FOR UPDATE SKIP LOCKED
  C->>C: process aggregate serially via advisory lock
  C->>O: mark dispatched
```

Two consumers may process different releases in parallel; the same release is serialised by `pg_try_advisory_lock(hash(aggregate_id))`. If the lock is unavailable, the row is released with `next_attempt_at = now() + 5s`.

## Delivery semantics and idempotency

| Consumer | Dedupe mechanism |
| --- | --- |
| Orchestrator command handler | `release_operations.operation_key` unique |
| Maintenance email sender | `notification_attempts` unique on `(approval_id, template, recipient)` |
| Telemetry window closer | `telemetry_windows` unique on `(release_id, stage_id, window_start)` |
| Ingress normaliser | `webhook_deliveries.delivery_id` unique |

## Backpressure

- Outbox backlog metric `outbox_lag_seconds`; alert at > 60 s.
- Ingest returns `429` when Redis token bucket is empty.
- Orchestrator limits concurrent provider calls to 8 (semaphore) to respect provider rate limits.

## Failure and partial success

| Situation | Behaviour |
| --- | --- |
| Consumer panics | Row remains; retry after lease expiry; `attempts` incremented |
| `attempts > 10` | Move to `dead_letter` table, emit `outbox.dead_lettered`, alert |
| Internal HTTP unavailable | Fallback to event-driven path or return `503` with `retry_after` |
| Provider rate limited (429) | Respect `Retry-After`; requeue with jitter |

## Dependencies

[event-driven-architecture](event-driven-architecture.md), [transactional-outbox](transactional-outbox.md).

## Acceptance criteria

- Envelope fields match those in [contract-testing](../11-testing/contract-testing.md).
- Every consumer in the dedupe table has a uniqueness constraint in the schema.
- Skew and signature checks are unit tested.

## Related documents

- [service-to-service-security](../03-backend/service-to-service-security.md)
- [idempotency](../03-backend/idempotency.md)
