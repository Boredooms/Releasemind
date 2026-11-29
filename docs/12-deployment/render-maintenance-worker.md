# Render: maintenance-worker

## Purpose

Configuration for scheduled jobs: approval expiry, retention, reconciliation, retries.

## Scope

One Render background worker.

## Settings

| Setting | Value |
| --- | --- |
| Type | Background Worker (Docker) |
| Dockerfile | `services/maintenance-worker/Dockerfile` |
| Port | none |
| Instances | 1 |
| Schedule | internal tokio intervals (no external cron needed) |

## Jobs and cadence

| Job | Interval | Purpose |
| --- | --- | --- |
| `approval_expiry` | 1 min | expire unusable approvals, emit audit |
| `outbox_retry` | 30 s | retry dead-lettered integrations |
| `drift_scan` | 15 min | reconciliation per active release |
| `retention_purge` | hourly | delete expired telemetry, anonymise old data |
| `invitation_cleanup` | hourly | expire invitations |
| `email_retry` | 1 min | retry failed notifications once |
| `orphan_scan` | hourly | find stages without windows, operations without verification |

## Required env

`DATABASE_URL`, `DATABASE_DIRECT_URL`, `REDIS_URL`, `RESEND_API_KEY`, `EMAIL_FROM`, `APP_BASE_URL`, `INTERNAL_SERVICE_SECRET`, `BETTERSTACK_HEARTBEAT_MAINTENANCE_URL`, `APP_ENV`, `RUST_LOG`, OTLP vars.

## Idempotency

Every job is idempotent and safe to run twice: expiry uses `WHERE used_at IS NULL AND expires_at < now()`, purge uses a bounded batch with a status marker, drift scan skips releases currently mid-operation.

## Missed runs

On start the worker runs overdue jobs immediately (based on `last_run_at` in `background_jobs`). A missed sweep is therefore caught up, not skipped — important for approval expiry, which affects correctness.

## Verification

- Logs show each job with duration and affected rows.
- Force a sweep in staging via a test-only endpoint (`APP_ENV != production`).
- Heartbeat visible.

## Acceptance criteria

- All jobs listed with cadence.
- Double-run produces no duplicate effects.
- Overdue jobs run on restart.

## Related documents

- [background-processing](../03-backend/background-processing.md)
- [maintenance-worker-service](../03-backend/maintenance-worker-service.md)
