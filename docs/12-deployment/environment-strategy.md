# Environment Strategy

## Purpose

Define the environments, their isolation and their purposes.

## Scope

All environments.

## Environments

| Environment | Purpose | Data | Provider instances |
| --- | --- | --- | --- |
| `local` | development | synthetic | mock provider, local Postgres/Redis (or free remote dev instances) |
| `staging` | integration, E2E, demos | synthetic | separate Supabase project, separate Flagsmith project, Clerk **dev** instance |
| `production` | customers | real | separate everything |

## Isolation rules

1. No shared database, Redis, Clerk app or Flagsmith project between environments.
2. No production secret in staging or local.
3. Staging uses Clerk development instance (test keys), production uses the live instance with production domain.
4. Preview deployments (Vercel) point at staging API, never production.
5. Telemetry API keys are per environment and never reused.

## Naming

| Resource | Pattern |
| --- | --- |
| Supabase project | `releasemind-staging`, `releasemind-prod` |
| Render services | `releasemind-<service>-staging` / `-prod` |
| Vercel project | `releasemind` (env-scoped) |
| Flagsmith project | `releasemind-demo-staging` / `releasemind-demo-prod` |
| Upstash | `releasemind-staging`, `releasemind-prod` |

## Configuration parity

The same code runs in all environments; only env vars differ. No `if env == production` branches except for: synthetic-data refusal, debug endpoints, log level, cookie flags. Those differences are listed in [configuration-management](../03-backend/configuration-management.md).

## Promotion

Build once → deploy to staging → verify → promote the same artefact to production. Frontend: build once per commit, promote the deployment. Backend: image digest promoted.

## Free-tier reality

The demo targets free/low tiers: services may sleep, restarts may be frequent, and cold starts are expected. Health checks and the UI must tolerate a 30–60 s cold start with a clear "reconnecting" state. This is a documented limitation, not a bug.

## Acceptance criteria

- Environment inventory documented and used consistently in all docs.
- No cross-environment credential.
- Parity differences limited to the documented list.

## Related documents

- [configuration-management](../03-backend/configuration-management.md)
- [secure-deployment](../10-security/secure-deployment.md)
