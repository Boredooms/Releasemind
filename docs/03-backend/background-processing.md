# Background Processing

## Purpose

Define how asynchronous work is scheduled, claimed, retried and observed across outbox consumers and the job queue.

## Scope

Outbox consumers and `background_jobs`. Outbox schema in [transactional-outbox](../02-architecture/transactional-outbox.md).

## Two queues, distinct purposes

| Queue | Purpose | Ordering | Retention |
| --- | --- | --- | --- |
| `outbox_events` | domain event propagation | per aggregate | 14 days |
| `background_jobs` | scheduled/deferred tasks (email, enrichment, prune) | none required | until completed + 7 days |

Do not use one for the other: events are facts, jobs are instructions.

## Polling loop

```text
loop {
  if !leader && job_requires_leader { sleep 5s; continue }
  let batch = claim(limit = 20, lease = 60s)
  if batch.is_empty() { sleep 500ms; continue }
  for item in batch { process(item) }   // bounded concurrency 4
  metrics.record(batch.len(), lag)
}
```

- Poll interval jittered ±20 % to avoid synchronised thundering herds.
- Empty polls back off to 2 s after 10 consecutive empties, reset on work.
- Each item processed in its own transaction; a failure does not abort siblings.

## Lease and recovery

| Parameter | Value |
| --- | --- |
| Lease | 60 s (jobs), 30 s (outbox) |
| Renewal | every lease/3 |
| Reclaim | if `locked_until < now()` |
| Max attempts | 5 (jobs), 10 (outbox → dead letter) |

On reclaim, the handler MUST be idempotent. Recovery of a partially applied provider operation is handled by `repair_operations`, which reconciles before retrying.

## Job definition

A job contains a `payload` (JSON), a `dedupe_key`, and an optional `run_at`. Handlers registered in a static map `job_type → handler`. Unknown types log `warn` and complete as `skipped` (never retried forever).

## Scheduling

| Kind | Mechanism |
| --- | --- |
| Immediate | insert with `run_at = now()` |
| Delayed | `run_at = now() + interval` |
| Recurring | leader loop computes the next bucket key and inserts if absent (dedupe key includes bucket) |

No cron library is required; bucket-based dedupe makes recurrence idempotent.

## Backpressure

- Claim batch size adapts: start 20, halve when processing p95 > 5 s, grow back after 10 fast batches.
- If provider rate limited, requeue with `Retry-After` and stop the batch early.
- If the DB pool is saturated, pause polling for 1 s (do not fight for connections).

## Observability

| Metric | Type | Alert |
| --- | --- | --- |
| `jobs_processed_total{type,status}` | counter | — |
| `jobs_duration_seconds` | histogram | p95 > 30 s |
| `queue_lag_seconds{queue}` | gauge | > 60 s |
| `jobs_failed_total{type}` | counter | > 5 in 5 min |
| `dead_letters_total` | counter | any |

Every job execution creates a span `job.execute` with `job.type`, `attempt`, `organization_id`.

## Testing

- Deterministic tests with a frozen clock and an in-memory queue.
- Reclaim test: kill the worker after claim, assert reprocessing without duplicate effects.
- Leader test: two workers, assert one active.

## Dependencies

[maintenance-worker-service](maintenance-worker-service.md).

## Acceptance criteria

- No job type lacking a handler exists in code.
- Lease reclaim verified by test.
- Queue lag visible on the ops dashboard.

## Related documents

- [background-jobs-schema](../06-database/background-jobs-schema.md)
- [chaos-testing](../11-testing/chaos-testing.md)
