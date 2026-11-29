# Idempotency

## Purpose

Guarantee that retries, double-clicks and duplicate deliveries produce one effect, at HTTP, event and provider layers.

## Scope

All mutating endpoints, event consumers, provider writes. Concurrency primitives in [concurrency-model](concurrency-model.md).

## Three layers

| Layer | Key | Storage | Window |
| --- | --- | --- | --- |
| HTTP | `Idempotency-Key` header | `idempotency_keys` | 24 h |
| Event | `event_id` + `operation_key` | `release_operations` | lifetime |
| Provider | deterministic operation key | provider request + local record | attempt window |

## HTTP idempotency

```sql
CREATE TABLE idempotency_keys (
  key text NOT NULL,
  organization_id uuid NOT NULL,
  endpoint text NOT NULL,
  request_hash text NOT NULL,
  response_status smallint,
  response_body jsonb,
  created_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (organization_id, endpoint, key)
);
```

Flow:

1. If key present and no row → insert `in_progress` row (unique constraint).
2. If row exists with same `request_hash` and a stored response → replay it with `Idempotent-Replayed: true`.
3. If row exists with different hash → `409 idempotency.key_reuse`.
4. If row exists `in_progress` → `409 idempotency.in_progress` with `Retry-After: 2`.
5. On completion, store status + body (capped 64 KiB).

Keys are required for: all release commands, approvals, integration connection, API key creation. Optional elsewhere (if absent, no dedupe guarantee).

## Operation keys

```text
operation_key = sha256(release_id | stage_id | desired_state_version | action)
```

`release_operations` has `UNIQUE (operation_key)`. A duplicate event finds the row:

| Row state | Action |
| --- | --- |
| `applied` + verified | return stored outcome (NoOp) |
| `in_flight`, lease valid | skip; another worker is handling |
| `in_flight`, lease expired | reconcile provider, then settle |
| `failed` | retry only if `attempts < 3` and failure is retryable |
| `orphaned` | reconcile before any retry |

`desired_state_version` increments when the stage's target percentage changes, so a genuinely new intent is a new key.

## Provider-level idempotency

Flagsmith's Management API does not guarantee idempotent PATCH semantics for our rule shape, so ReleaseMind does **not** rely on provider-side dedupe:

1. Pre-read current segment.
2. If already at desired percentage → record `applied` with `source=pre_verified`, no write.
3. Else write once.
4. Read back; on mismatch, retry (≤ 3) with jitter.
5. On timeout, reconcile with GET before any retry.

## Telemetry ingestion idempotency

`telemetry_events.event_id` is the primary key (client-generated UUIDv7) with `ON CONFLICT DO NOTHING`. Duplicate inserts are counted as `duplicates` in the response, not errors.

## Webhook idempotency

`webhook_deliveries.delivery_id` unique. Duplicate returns `200 {"status":"duplicate"}` with no side effects.

## Email idempotency

`notification_attempts` unique on `(approval_id, template, recipient_hash)`. A retry of the same event does not send a second email.

## Failure semantics

| Case | Result |
| --- | --- |
| Same key, same body, after success | replay stored response |
| Same key, different body | 409 |
| Same key while in flight | 409 with retry hint |
| Event replay after apply | NoOp, audited as `no_op_replay` |
| Provider write succeeded, DB failed | `orphaned` → reconcile repairs |

## Dependencies

[concurrency-model](concurrency-model.md), [transactional-outbox](../02-architecture/transactional-outbox.md).

## Acceptance criteria

- Duplicate advance request yields one provider write (test).
- Replayed approval returns the same decision, no second consumption.
- `idempotency.keys_reused_total` metric exists and is zero in a normal run.

## Related documents

- [idempotency-headers](../05-api/idempotency-headers.md)
- [release-recovery](../08-release-management/release-recovery.md)
