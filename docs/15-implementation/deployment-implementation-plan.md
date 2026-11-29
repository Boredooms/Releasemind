# Deployment Implementation Plan

## Purpose

Sequence the platform work needed to run the system for real.

## Scope

Infrastructure and pipelines.

## Order

| Step | Work | Proof |
| --- | --- | --- |
| 1 | Supabase staging project + roles + migrations | app role CRUD works |
| 2 | Upstash staging database | `PING` over TLS |
| 3 | Clerk development instance + staging origins | sign-in works |
| 4 | Flagsmith staging project | token read works |
| 5 | Dockerfiles + compose | local full stack runs |
| 6 | Render staging services (5) | health green |
| 7 | Vercel project + env vars + preview protection | preview deploys |
| 8 | CI pipeline | all jobs green |
| 9 | Staging auto-deploy + smoke tests | push → verified deploy |
| 10 | Better Stack monitors + heartbeats | alerts visible |
| 11 | Production projects (parallel set) | production health green |
| 12 | Production promotion workflow + approval | deploy with approval |
| 13 | Rollback rehearsal | < 5 min rollback |
| 14 | Restore drill | documented RTO |

## Rules

- Never reuse staging credentials in production.
- Provision production **after** staging is proven; copy configuration, not secrets.
- Each step updates the documented env var table when a new variable appears.
- Deployment changes are reviewed by a second person.

## Traps

| Trap | Consequence |
| --- | --- |
| Free-tier sleep during demos | visible cold starts |
| Pooler used for migrations | advisory lock and DDL issues |
| Preview pointed at production API | data corruption |
| No approval gate | accidental production deploy |

## Acceptance criteria

- Steps 1–14 complete before production exposure.
- Readiness checklist signed.
- Rollback and restore rehearsed.

## Related documents

- [production-readiness-checklist](../12-deployment/production-readiness-checklist.md)
- [github-actions-cd](../12-deployment/github-actions-cd.md)
