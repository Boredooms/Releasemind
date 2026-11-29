# GitHub Actions CD

## Purpose

Define how builds reach staging and production.

## Scope

Deployment automation.

## Pipelines

| Trigger | Target | Approval |
| --- | --- | --- |
| Push to `main` | staging (all services + frontend preview→staging alias) | none |
| Manual workflow `promote` | production | required (GitHub Environment) |
| Tag `v*` | production | required |

## Staging deploy

1. CI green.
2. Build images tagged `:<sha>`, push to the registry.
3. Trigger Render deploy hooks for the five services (or rely on Render auto-deploy on `main`, which is simpler and preferred).
4. Run migrations against staging `DATABASE_DIRECT_URL` **before** service rollout (expand-only migrations).
5. Wait for `/health/ready` on all web services (bounded 5 min).
6. Run smoke tests: `GET /api/v1/system-status`, create-and-delete a test release, send one telemetry event.
7. Notify on failure.

## Production deploy

1. Operator triggers `promote` with the staging-verified SHA.
2. Environment protection requires a reviewer.
3. Migrations run (expand-only; destructive changes are a separate, later change).
4. Render deploys by digest; Vercel promotes the same commit's build (or rebuilds, documented).
5. Health checks and smoke tests.
6. Record the deploy in [production-release-process](production-release-process.md).

## Rollback path

Redeploy the previous digest via Render and the previous Vercel deployment. The workflow stores the last good SHA so rollback is one click, not archaeology.

## Safety rules

1. No automatic production deploy from `main`.
2. Migrations never destructive in the same deploy as code that depends on them.
3. Smoke test failure after deploy triggers an immediate page and a documented rollback decision.
4. Deploy window: avoid Friday afternoons for production.

## Secrets

| Secret | Used by |
| --- | --- |
| `RENDER_DEPLOY_HOOK_*` | deploy trigger |
| `RENDER_API_KEY` | status checks (optional) |
| `VERCEL_TOKEN` | promotion/rollback (optional) |
| `DATABASE_DIRECT_URL` (production environment secret) | migrations |

Secrets are environment-scoped; the production environment requires approval to access them.

## Acceptance criteria

- Staging deploys automatically on green `main`.
- Production requires manual approval and records the SHA.
- Rollback documented and rehearsed once.

## Related documents

- [github-actions-ci](github-actions-ci.md)
- [deployment-rollback](deployment-rollback.md)
