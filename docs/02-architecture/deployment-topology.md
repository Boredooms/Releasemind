# Deployment Topology

## Purpose

Map containers to providers, regions, domains and network paths, including what is public and what is private.

## Scope

Topology and exposure. Provider configuration steps live in [12-deployment](../12-deployment/deployment-overview.md).

## Topology

```mermaid
flowchart TB
  subgraph Internet
    U[Users]
    GH[GitHub]
    CApp[Customer app]
  end
  subgraph Vercel["Vercel (global CDN)"]
    W[releasemind.app - SPA]
  end
  subgraph Render["Render (single region)"]
    CP[api.releasemind.app]
    IN[ingest.releasemind.app]
    TE[telemetry.releasemind.app]
    ORC[orchestrator worker]
    MW[maintenance worker]
  end
  subgraph Supabase["Supabase (managed PostgreSQL)"]
    PG[(Primary + pooler)]
  end
  subgraph Upstash
    RD[(Redis, TLS)]
  end
  subgraph SaaS
    CL[Clerk]
    FS[Flagsmith]
    RS[Resend]
    BS[Better Stack]
  end
  U --> W
  W --> CP
  W --> CL
  GH --> IN
  CApp --> TE
  CP --> PG
  IN --> PG
  TE --> PG
  ORC --> PG
  MW --> PG
  CP --> RD
  TE --> RD
  ORC --> RD
  ORC --> FS
  CP --> FS
  MW --> RS
  CP --> BS
  IN --> BS
  TE --> BS
  ORC --> BS
  MW --> BS
```

## Hostnames

| Hostname | Points to | Public | Auth |
| --- | --- | --- | --- |
| `releasemind.app` | Vercel project | yes | Clerk session |
| `api.releasemind.app` | Render control-plane | yes | JWT |
| `ingest.releasemind.app` | Render integration-ingress | yes | HMAC webhook |
| `telemetry.releasemind.app` | Render telemetry-engine | yes | API key |
| orchestrator / maintenance | Render background workers | no public route | n/a |

Naming for non-production: `staging` prefix (`staging-api.releasemind.app`) or Vercel preview URLs.

## Network and ports

| Component | Inbound | Outbound |
| --- | --- | --- |
| Vercel SPA | 443 | HTTPS to api host, Clerk |
| control-plane | 443 → `$PORT` | Supabase 5432 (TLS) or pooler 6543, Upstash 6379 TLS, Clerk, Flagsmith, Resend, OTLP |
| integration-ingress | 443 | Supabase, OTLP |
| telemetry-engine | 443 | Supabase, Upstash, OTLP |
| orchestrator | health port only | Supabase, Upstash, Flagsmith, OTLP |
| maintenance | health port only | Supabase, Upstash, Resend, OTLP |

## Environment separation

| Environment | Frontend | Backend | DB | Redis | Clerk | Flagsmith |
| --- | --- | --- | --- | --- | --- | --- |
| local | Vite dev server | native cargo | local Postgres (Docker) | local Redis (Docker) | Clerk dev app | Flagsmith dev project |
| staging | Vercel preview | Render staging services | Supabase branch or separate project | Upstash staging DB | Clerk staging instance | Flagsmith staging environment |
| production | Vercel production | Render production services | Supabase production | Upstash production | Clerk production | Flagsmith production env |

Full detail: [environment-strategy](../12-deployment/environment-strategy.md).

## Region strategy

All backend compute, PostgreSQL and Redis SHOULD share one region to avoid cross-region latency on the verification path. Vercel serves the SPA globally; the API call is the only cross-region hop.

## Failure domains

| Domain failure | Impact | Mitigation |
| --- | --- | --- |
| Render region outage | API + workers down | documented restore in second region; RTO 60 min |
| Supabase outage | everything read/write blocked | read-only banner; retry; restore |
| Upstash outage | degraded mode | DB locks, local limits |
| Vercel outage | UI unavailable | API still healthy; status page |
| Flagsmith outage | stage application blocked | hold state, no false success |

## Dependencies

[container-architecture](container-architecture.md), [render-backend-deployment](../12-deployment/render-backend-deployment.md).

## Acceptance criteria

- Hostnames in the table match the Render/Vercel configuration documents.
- Only three public backend routes exist.
- No service exposes a database port publicly beyond the provider's managed endpoint.

## Related documents

- [production-release-process](../12-deployment/production-release-process.md)
- [uptime-and-sla-strategy](../12-deployment/uptime-and-sla-strategy.md)
