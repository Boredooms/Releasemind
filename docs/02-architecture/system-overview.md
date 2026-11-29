# System Overview

## Purpose

Describe ReleaseMind as a system: its actors, containers, external providers, primary flows and the invariants that hold across all of them.

## Scope

The whole platform at container level. Service internals begin at [component-architecture](component-architecture.md).

## System context

```mermaid
flowchart TB
  subgraph Users
    RM[Release manager]
    AP[Approver]
    AD[Admin]
    AU[Auditor]
  end
  subgraph ReleaseMind
    WEB[Web app - React/Vite/Vercel]
    CP[Control Plane API]
    ING[Integration Ingress]
    ORC[Release Orchestrator]
    TEL[Telemetry Engine]
    MW[Maintenance Worker]
    DB[(PostgreSQL - Supabase)]
    RD[(Redis - Upstash)]
  end
  subgraph Providers
    FS[Flagsmith]
    GH[GitHub]
    CL[Clerk]
    RS[Resend]
    OT[Better Stack / OTLP]
  end
  RM --> WEB
  AP --> WEB
  AD --> WEB
  AU --> WEB
  WEB -->|HTTPS JSON| CP
  WEB -->|JWT| CL
  CP --> DB
  CP --> RD
  CP -->|publish| DB
  ING --> DB
  GH -->|webhooks| ING
  ORC --> DB
  ORC -->|Management API| FS
  TEL --> DB
  TEL --> RD
  MW --> DB
  MW --> RS
  CP --> RS
  CP --> OT
  ORC --> OT
  TEL --> OT
  ING --> OT
  MW --> OT
```

## Containers

| Container | Type | Responsibility | Scale unit |
| --- | --- | --- | --- |
| Web app | Static SPA on Vercel | UI, Clerk session, typed API client | CDN |
| Control Plane API | Render web service (Rust/Axum) | Public REST API, authz, CRUD, timeline, audit queries | Horizontal |
| Integration Ingress | Render web service (Rust/Axum) | GitHub/Flagsmith webhooks, signature verification, normalisation | Horizontal |
| Release Orchestrator | Render worker (Rust) | State machine execution, provider writes, verification, guardrails | Single writer per release (lock) |
| Telemetry Engine | Render web service (Rust/Axum) + window worker | Ingest, attribution, aggregation | Horizontal |
| Maintenance Worker | Render worker (Rust) | Outbox relay, retries, drift reconcile, emails, expiry sweeps | Single active (leader lock) |

## Primary flows

1. **Command flow:** UI → Control Plane → DB transaction (state + audit + outbox) → Orchestrator consumes → provider write → verification → DB.
2. **Evidence flow:** Application → Telemetry Engine → `telemetry_events` → windows → decision → Orchestrator.
3. **Ingress flow:** GitHub → Ingress → normalised event → DB → Orchestrator/Control Plane.
4. **Notification flow:** outbox → Maintenance Worker → Resend.

## Invariants

| # | Invariant | Enforcement |
| --- | --- | --- |
| I1 | Every tenant row carries `organization_id` | Schema + query layer + tests |
| I2 | No transition without an audit row and outbox row | Single repository function |
| I3 | No provider write recorded applied without verification | `verified_at` NOT NULL constraint on applied operations |
| I4 | Guardrail decisions are deterministic functions of stored inputs | Input hash stored with decision |
| I5 | Missing evidence yields `UNKNOWN` | Decision enum + sufficiency check |
| I6 | One approval authorises one transition | `approvals.consumed_at` + row lock |
| I7 | Exposure never exceeds the authorised stage | Desired-state computation from active stage only |

## Non-goals of this architecture

No service mesh, no message broker, no separate analytics store, no per-service database. See [microservices-architecture](microservices-architecture.md).

## Dependencies

[architecture-principles](architecture-principles.md).

## Acceptance criteria

- The container table matches [deployment-topology](deployment-topology.md) one-to-one.
- Every invariant has an automated test.

## Related documents

- [high-level-architecture](high-level-architecture.md)
- [container-architecture](container-architecture.md)
- [data-flow](data-flow.md)
