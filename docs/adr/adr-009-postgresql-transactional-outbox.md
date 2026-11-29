# ADR-009: PostgreSQL transactional outbox for cross-service work

## Status

Accepted — 2026-11-28.

## Context

A release transition must (a) persist new state and (b) cause a provider write and verification. Doing both in one request couples availability; doing them via a queue loses atomicity between DB commit and enqueue.

## Decision

Write state and an `outbox_events` row in the **same transaction**. A relay inside the orchestrator claims rows with `FOR UPDATE SKIP LOCKED`, performs the provider operation idempotently (`operation_key` unique), verifies, and marks the row done. Failures retry with backoff and eventually dead-letter.

## Rationale

- Atomicity: no state change without an intent record, no intent without state.
- Recovery: restarts resume from the outbox; no lost operations.
- Ordering: per-release ordering achievable by claiming in id order.
- Observability: lag is a first-class metric.

## Consequences

| Positive | Negative |
| --- | --- |
| Exactly-once effects via idempotency | more DB write load than a queue |
| Survives crashes and deploys | relay is a single point unless partitioned |
| Auditable intent | polling adds latency (≤ 1 s) |

Rules: the relay is the only place that performs provider writes; `operation_key = (release_id, stage_id, action, attempt_generation)`; attempts are bounded.

Rejected: Redis queue (dual-write problem), direct synchronous call in the request (long requests, partial failure), CDC/Debezium (operational complexity at this scale).

## Related

- [transactional-outbox](../02-architecture/transactional-outbox.md)
- [outbox-schema](../06-database/outbox-schema.md)
