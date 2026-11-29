# Backup and Recovery

## Purpose

Define backup coverage, restore procedures, and the verification that makes recovery credible.

## Scope

PostgreSQL backups and restore. Redis is intentionally excluded (non-durable by design).

## Coverage

| Asset | Mechanism | Frequency | Retention |
| --- | --- | --- | --- |
| PostgreSQL | Supabase automated daily backup | daily | plan-dependent (verify) |
| PostgreSQL | Point-in-time recovery (WAL) | continuous | plan-dependent |
| PostgreSQL | Pre-migration manual snapshot | per destructive migration | 30 days |
| Object exports | none (no file storage) | — | — |
| Configuration | environment variables in provider dashboard | per change | provider-managed |
| Migrations | git | per commit | permanent |
| Audit exports | operator-triggered CSV | on demand | operator |

> **UNVERIFIED:** exact Supabase backup retention and PITR window depend on the project plan. Verify in the Supabase dashboard before go-live and record the observed values here with a date.

## RPO / RTO targets

| Target | Value | Basis |
| --- | --- | --- |
| RPO | ≤ 5 minutes | WAL streaming (plan-dependent) |
| RTO | ≤ 60 minutes | documented restore drill |
| Restore verification | ≤ 15 minutes after restore | smoke test set |

## Restore procedure (production)

1. Declare incident; freeze deploys.
2. Identify the target timestamp (incident start, minus safety margin).
3. Create a **new** Supabase project/branch from the backup or PITR — never restore in place first.
4. Point a staging deployment at the restored database; run the verification set (below).
5. If healthy, update `DATABASE_URL` and `DATABASE_DIRECT_URL` for production services; restart.
6. Run `sqlx migrate info` to confirm the schema version matches the deployed code.
7. Resume operations; reconcile provider state (see below).

## Post-restore reconciliation

Database state may be behind provider state. Required steps:

1. Run `reconcile_drift` for all active releases.
2. Inspect `release_operations` for `in_flight` rows older than 10 minutes; the repair job settles them by reading provider state.
3. Compare `outbox_events` tail with provider operations performed after the restore point; replay missing events only if their effects are absent.
4. Confirm approvals pending at restore still have valid expiry windows; expired ones are swept.

## Verification set

| Check | Pass condition |
| --- | --- |
| Schema version | ≥ expected by the deployed code |
| Row counts | organizations, releases, audit within 5 % of pre-incident |
| Sample release | loads with stages and latest decision |
| Auth | a test user can call `/me` |
| Write path | create a draft release in a test project, then delete it |
| Provider read | flags endpoint returns data |

## Drills

Quarterly, on a staging copy:

1. Restore to a new project.
2. Time the restore; record actual RTO.
3. Run the verification set.
4. Record results in the ops log; update this document if the procedure changed.

## What is not recoverable

- Telemetry older than the retention window.
- Redis keys (locks, rate limits) — rebuilt automatically.
- Emails already sent.
- Provider state changes made outside ReleaseMind (recoverable only from the provider's own history).

## Security

- Backups contain tenant data: restrict access to the database owner role.
- Restored copies for testing must be anonymised (replace user emails) before being used outside the production project.
- Never copy a production dump into a local development environment.

## Dependencies

[migrations-strategy](migrations-strategy.md), [disaster-recovery](../14-operations/disaster-recovery.md).

## Acceptance criteria

- A restore drill has been completed and timed before launch.
- Verification set is scripted and runs in minutes.
- RPO/RTO numbers here reflect observed values, with dates.

## Related documents

- [backup-and-restore](../12-deployment/backup-and-restore.md)
- [disaster-recovery](../14-operations/disaster-recovery.md)
