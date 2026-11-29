# Backup and Restore

## Purpose

Define backup coverage and a tested restore procedure.

## Scope

PostgreSQL primarily; Redis needs none.

## Coverage

| Data | Backup | Retention |
| --- | --- | --- |
| PostgreSQL | provider daily automated (+ PITR if available) | plan-dependent |
| Redis | none (no authoritative data) | n/a |
| Object storage | none (v1 has none) | n/a |
| Code | git | permanent |
| Secrets | provider stores; documented names only | as configured |
| Audit | included in DB backup; 24-month retention policy | 24 months |

## Restore drill (quarterly)

1. Create a scratch Supabase project.
2. Restore the latest backup into it.
3. Run `sqlx migrate run` to confirm schema version.
4. Run the integrity script: orphan checks, count spot checks for releases/audit.
5. Point a local control-plane at the scratch DB and load the Command Center.
6. Record: time to restore, data loss window, issues.

Target: restore under 60 min for demo scale; data loss ≤ 24 h (or ≤ PITR granularity).

## Restore to production

Only after an incident decision. Steps: pause all workers (scale to zero), restore, run integrity checks, resume workers, verify health, post an incident note. Restoring while workers run risks duplicate processing.

## Tested partially

> The drill above is specified but **not yet executed** — there is no deployed environment in this documentation phase. It must be executed before the first production customer onboarding.

## What is not backed up

- Redis (by design).
- Provider configuration (Flagsmith state is customer-owned; we record what we applied in audit but we do not back up their flags).
- Observability data.

## Acceptance criteria

- Drill executed and recorded before GA.
- Restore procedure documented with the pause-workers step.
- Retention matches documented policy.

## Related documents

- [backup-and-recovery](../06-database/backup-and-recovery.md)
- [disaster-recovery](../14-operations/disaster-recovery.md)
