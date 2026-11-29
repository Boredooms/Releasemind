# Maintenance Worker Service

## Purpose

Specify background maintenance: email delivery, approval expiry, drift reconciliation, job retries, retention pruning and recovery repairs.

## Scope

`services/maintenance-worker`. Jobs also described in [background-processing](background-processing.md).

## Responsibility

Run scheduled and queued maintenance jobs exactly once per schedule with leader election. It must not create releases, change exposure (except the documented drift pause), or serve user traffic.

## Job catalog

| Job | Trigger | Frequency | Effect | Idempotency key |
| --- | --- | --- | --- | --- |
| `send_email` | outbox event | immediate | Resend API call | `(approval_id, template, recipient)` |
| `expire_approvals` | schedule | every 60 s | set expired, emit event | `(approval_id, expiry)` |
| `reconcile_drift` | schedule | every 15 min per active release | compare provider, insert drift | `(release_id, bucket_15m)` |
| `repair_operations` | schedule | every 5 min | reconcile orphaned `in_flight` operations | `(operation_id, attempt)` |
| `retry_dead_letters` | manual / schedule | hourly | replay safe event types | `(event_id, replay_n)` |
| `prune_retention` | schedule | daily 03:00 UTC | delete expired rows in batches | `(table, date)` |
| `close_stale_windows` | schedule | every 5 min | ask telemetry to close | `(release_id, window_start)` |
| `warm_services` | schedule | every 10 min (demo) | GET `/health/ready` on each service | timestamp bucket |
| `sync_installation_repos` | event | on connect | fetch repo list | `(integration_id, day)` |

## Leader election

```text
try SET rm:{env}:leader:maintenance <instance_id> NX PX 30000
renew every 10000 ms (SET XX PX 30000 if value matches)
fallback: pg_try_advisory_lock(hash('maintenance:leader'))
```

Only the leader claims jobs. Non-leaders idle and retry acquiring. On Redis failure, the DB advisory lock is used so exactly one instance remains active.

## Job claiming

Jobs live in `background_jobs`:

```sql
CREATE TABLE background_jobs (
  id uuid PRIMARY KEY,
  job_type text NOT NULL,
  dedupe_key text NOT NULL,
  payload jsonb NOT NULL,
  organization_id uuid NOT NULL,
  run_at timestamptz NOT NULL DEFAULT now(),
  attempts smallint NOT NULL DEFAULT 0,
  max_attempts smallint NOT NULL DEFAULT 5,
  status text NOT NULL DEFAULT 'pending',
  locked_by text,
  locked_until timestamptz,
  last_error text,
  created_at timestamptz NOT NULL DEFAULT now(),
  completed_at timestamptz,
  UNIQUE (job_type, dedupe_key)
);
```

Claim with `FOR UPDATE SKIP LOCKED` ordered by `run_at`, limit 20, set `locked_until = now() + 60s`.

## Email

| Template | Trigger | Recipients |
| --- | --- | --- |
| `approval_requested` | `approval.requested` | org members with `approval:decide` |
| `approval_decided` | `approval.decided` | requester |
| `release_paused` | `rollout.paused` | release managers + approvers |
| `release_completed` | `release.completed` | project members |
| `incident_opened` | `incident.opened` | admins |
| `invitation` | `organization.member.invited` | invitee |

Rules: plain-text + HTML, no metrics payload inline beyond summary numbers, link to app with deep link, unsubscribe only for non-transactional (none in v1). Failure retried 3× then recorded `failed` and visible in UI.

## Drift reconciliation detail

For each release in `running`/`awaiting_approval` with a mapped environment:

1. Read segment + feature state.
2. Compare with `release_operations.observed_state` of the active stage.
3. If equal → update `last_reconciled_at`.
4. If different and no audit action explains it → insert `integration_drift`, emit `drift.detected`.
5. If exposure changed outside the active stage → the orchestrator pauses the release on consuming the event.

Difference classification:

| Class | Example | Action |
| --- | --- | --- |
| `exposure_changed` | 10 % → 100 % | pause |
| `feature_disabled` | override off | pause + alert |
| `segment_deleted` | 404 | pause + integration invalid |
| `cosmetic` | description changed | record only |

## Retention pruning

| Table | Age | Batch |
| --- | --- | --- |
| `telemetry_events` | 30 days | 10 000/loop |
| `outbox_events` (dispatched) | 14 days | 10 000 |
| `webhook_deliveries` | 30 days | 5 000 |
| `idempotency_keys` | 24 h | 5 000 |
| `audit_logs` | 24 months | 5 000 |

Pruning runs in short transactions to avoid lock pileups and skips tables over a row-count guard unless forced.

## Health

- `/health/live`: process alive.
- `/health/ready`: DB reachable, leader state known, job loop ticking within 90 s.
- On Render background workers, readiness is informational; platform health is the process.

## Dependencies

[transactional-outbox](../02-architecture/transactional-outbox.md), [resend-integration](../07-integrations/resend-integration.md).

## Acceptance criteria

- Two instances never run the same job (leader test with forced failover).
- Expired approval cannot be approved after sweep.
- Drift pause never occurs without a recorded diff.
- Email failure is visible in the approval UI ("notification failed — resend").

## Related documents

- [flagsmith-drift-detection](../07-integrations/flagsmith-drift-detection.md)
- [data-retention](../06-database/data-retention.md)
- [background-jobs-schema](../06-database/background-jobs-schema.md)
