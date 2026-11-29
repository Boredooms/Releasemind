# Deployment Overview

## Purpose

Map the deployment topology, the order of operations and the documents that implement it.

## Scope

Everything from local dev to production.

## Topology

| Component | Platform | Count |
| --- | --- | --- |
| Frontend | Vercel | 1 project, 2 environments |
| control-plane | Render web service | 1 |
| integration-ingress | Render web service | 1 |
| release-orchestrator | Render worker | 1 |
| telemetry-engine | Render web service | 1 |
| maintenance-worker | Render worker | 1 |
| Database | Supabase PostgreSQL | 1 per environment |
| Cache/limits | Upstash Redis | 1 per environment |
| Auth | Clerk | 1 app per environment |
| Flags | Flagsmith | 1 project per environment (demo) |
| Email | Resend | 1 domain |
| Observability | Better Stack + OTLP | 1 source |

## Order of first deployment

```mermaid
flowchart LR
  A[Supabase] --> B[Migrations]
  B --> C[Upstash]
  C --> D[Clerk]
  D --> E[Flagsmith]
  E --> F[Render services]
  F --> G[Vercel frontend]
  G --> H[Smoke tests]
```

## Environments

`local` → `staging` → `production`. See [environment-strategy](environment-strategy.md).

## Repo layout assumption

The documentation describes a monorepo: `apps/web` (frontend), `services/*` (Rust), `crates/*` (shared), `migrations/`, `docs/`. If the implementation splits repositories, the deployment steps remain valid per service.

## Deployment is not publication

A successful deploy does not mean the product is correct. Verification is: health endpoints green, a full demo journey completed in staging, then the same in production.

## Related documents

- [local-development](local-development.md)
- [github-actions-cd](github-actions-cd.md)
