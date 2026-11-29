# Deployment Rollback

## Purpose

Define how to undo a bad deploy safely.

## Scope

Platform rollback (not release rollback, which is a product feature).

## Decision

| Symptom | Action |
| --- | --- |
| 5xx spike after deploy | roll back immediately |
| Health checks failing | roll back |
| Migration error | stop, assess, forward-fix or restore |
| Behaviour regression (no outage) | roll back if user-impacting, else forward-fix |
| Security issue | roll back first, then fix |

Rule: prefer rollback over debugging in production when users are affected.

## Backend rollback

1. Render → service → Deploys → select the previous successful deploy → **Redeploy**.
2. Repeat for each affected service (they deploy independently).
3. Verify `/health/ready` and `/api/v1/system-status`.
4. Confirm workers restarted and acquired leadership (orchestrator logs).
5. Post the rollback note.

Downtime: ~1–3 min per service on the free tier. State changes already made by the orchestrator (a stage applied) are **not** undone by a code rollback — that is a product-level rollback decision.

## Frontend rollback

Vercel → Deployments → previous deployment → **Promote to Production**. Instant, no rebuild.

## Database

Migrations are expand-only, so a code rollback works with the new schema. Never roll back a migration by running a down script in production without a tested plan; restore from backup as a last resort ([backup-and-restore](backup-and-restore.md)).

## What rollback does not fix

| Case | Correct action |
| --- | --- |
| Bad feature flag applied to customers | product rollback ([rollback-policy](../08-release-management/rollback-policy.md)) |
| Corrupted data written by the bug | data repair, plus rollback |
| Provider outage | not a rollback; pause releases |

## Rehearsal

Once per milestone: deploy a deliberately broken staging build, roll back, measure time. Target < 5 min end to end.

## Acceptance criteria

- Rollback documented for both platforms.
- Rehearsal recorded with timing.
- Team knows rollback does not undo applied flags.

## Related documents

- [production-release-process](production-release-process.md)
- [failure-runbooks](../14-operations/failure-runbooks.md)
