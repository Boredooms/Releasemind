# Production Maintenance

## Purpose

Define planned work that may affect availability.

## Scope

Maintenance windows and their communication.

## What requires a window

| Work | Window | Expected impact |
| --- | --- | --- |
| Table rewrite / non-concurrent index | yes | seconds–minutes of blocking |
| Provider credential rotation | no, but announce | brief integration errors |
| Instance resize | yes | 1–3 min restart |
| Migration with backfill | yes (if large) | slow queries during run |
| Dependency major upgrade | yes | restart per service |

## Procedure

1. Choose a window with the lowest usage; avoid customer demos.
2. Announce 48 h ahead (24 h for urgent) in-app and by email to affected orgs.
3. Pause monitors for the window in Better Stack (else false alerts).
4. Take a backup snapshot before destructive work.
5. Execute with a rollback plan and a second person watching metrics.
6. Verify health, a sample release read, and ingest.
7. Close the window; post a summary.

## During a window

- Releases that would advance are paused automatically if the orchestrator is down; owners are notified.
- Telemetry sent during a DB outage is rejected (not buffered) — the sender sees errors and can retry with the same `event_id`.
- Do not start a maintenance window during an active SEV1/SEV2.

## Post-window

- Confirm no windows were left open incorrectly.
- Check outbox lag returned to baseline.
- Record duration and impact actual vs expected.

## Acceptance criteria

- Every window announced and recorded.
- Backup taken before destructive work.
- Impact documented.

## Related documents

- [database-operations](database-operations.md)
- [deployment-overview](../12-deployment/deployment-overview.md)
