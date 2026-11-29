# Background Jobs Schema

## Purpose

Define the job queue used for deferred and scheduled work.

## Scope

`background_jobs`. Worker design in [maintenance-worker-service](../03-backend/maintenance-worker-service.md).

## Table

```sql
CREATE TABLE background_jobs (
  id              uuid PRIMARY KEY,
  organization_id uuid NOT NULL,
  job_type        text NOT NULL CHECK (job_type IN
                    ('send_email','expire_approvals','reconcile_drift','repair_operations',
                     'retry_dead_letters','prune_retention','close_stale_windows',
                     'warm_services','enrich_change','generate_autopsy','export_audit')),
  dedupe_key      text NOT NULL,
  payload         jsonb NOT NULL,
  priority        smallint NOT NULL DEFAULT 100 CHECK (priority BETWEEN 1 AND 999),
  run_at          timestamptz NOT NULL DEFAULT now(),
  attempts        smallint NOT NULL DEFAULT 0,
  max_attempts    smallint NOT NULL DEFAULT 5 CHECK (max_attempts BETWEEN 1 AND 20),
  status          text NOT NULL DEFAULT 'pending'
                    CHECK (status IN ('pending','running','completed','failed','skipped')),
  locked_by       text,
  locked_until    timestamptz,
  last_error      text,
  created_at      timestamptz NOT NULL DEFAULT now(),
  completed_at    timestamptz,
  UNIQUE (job_type, dedupe_key)
);
CREATE INDEX idx_jobs_claimable ON background_jobs (priority, run_at)
  WHERE status = 'pending';
CREATE INDEX idx_jobs_stale_lock ON background_jobs (locked_until)
  WHERE status = 'running';
CREATE INDEX idx_jobs_org_type ON background_jobs (organization_id, job_type, created_at DESC);
```

## Claim query

```sql
WITH claimable AS (
  SELECT id FROM background_jobs
  WHERE status = 'pending' AND run_at <= now()
  ORDER BY priority, run_at
  LIMIT $1
  FOR UPDATE SKIP LOCKED
)
UPDATE background_jobs j
SET status = 'running', locked_by = $2, locked_until = now() + interval '60 seconds',
    attempts = j.attempts + 1
FROM claimable c WHERE j.id = c.id
RETURNING j.*;
```

## Lifecycle

```mermaid
stateDiagram-v2
    [*] --> pending
    pending --> running: claimed
    running --> completed: success
    running --> pending: failure, attempts < max
    running --> failed: attempts = max
    running --> pending: lease expired
    pending --> skipped: unknown type
```

## Recurring jobs

No scheduler table. Recurrence is expressed by inserting a job with a bucket key: `dedupe_key = 'bucket:' || to_char(date_trunc('hour', now()), 'YYYYMMDDHH24')`. The leader loop attempts the insert; the unique constraint makes it idempotent.

## Retention

Completed jobs: 7 days. Failed: 90 days. Purged in batches.

## Security considerations

- Payloads contain ids, never secrets; email templates reference ids resolved at send time.
- `dedupe_key` must not include tenant data beyond ids.
- Jobs cannot be created by end users directly; only by services.

## Testing considerations

- Two workers claim disjoint sets.
- A crashed worker's job is reclaimed after 60 s.
- Duplicate `(job_type, dedupe_key)` has no second effect.
- `max_attempts` respected.

## Acceptance criteria

- No job type outside the CHECK list is inserted (compile-time enum matches).
- Claim order respects priority then `run_at`.
- Completed job retention verified.

## Related documents

- [background-processing](../03-backend/background-processing.md)
- [maintenance-worker-service](../03-backend/maintenance-worker-service.md)
