# High-Level Architecture

## Purpose

Show how requests, jobs and events move through the platform, including synchronous boundaries, asynchronous hand-offs and failure compensation.

## Scope

End-to-end topology. Container list in [system-overview](system-overview.md); deployment placement in [deployment-topology](deployment-topology.md).

## Layered view

```mermaid
flowchart TB
  subgraph Edge
    CDN[Vercel edge / SPA]
  end
  subgraph API
    CP[Control Plane]
    IN[Integration Ingress]
    TE[Telemetry Engine]
  end
  subgraph Async
    OB[(outbox_events)]
    ORC[Release Orchestrator]
    MW[Maintenance Worker]
  end
  subgraph Data
    PG[(PostgreSQL)]
    RDS[(Redis)]
  end
  subgraph Ext
    FSM[Flagsmith API]
    GH[GitHub API]
    RS[Resend]
  end
  CDN --> CP
  CP --> PG
  CP --> OB
  IN --> PG
  IN --> OB
  TE --> PG
  TE --> RDS
  OB --> ORC
  OB --> MW
  ORC --> FSM
  ORC --> PG
  MW --> RS
  MW --> PG
  CP --> GH
```

## Request paths

| Path | Latency budget | Writes | Async work |
| --- | --- | --- | --- |
| Read (list/detail) | ≤ 200 ms p95 | none | none |
| Command (create/approve) | ≤ 400 ms p95 | release/approval + audit + outbox | orchestration |
| Ingest batch | ≤ 300 ms for 500 events | events + counters | window close |
| Webhook | ≤ 150 ms | raw event + normalised row + outbox | analysis |

Rule: **no HTTP request performs a provider write.** Provider writes happen only in the orchestrator after an outbox event. This keeps the API responsive and makes retries safe.

## Synchronous vs asynchronous boundary

```mermaid
sequenceDiagram
  participant UI
  participant CP as Control Plane
  participant DB as PostgreSQL
  participant ORC as Orchestrator
  participant FS as Flagsmith
  UI->>CP: POST /releases/{id}/advance
  CP->>DB: BEGIN; validate; update stage=authorized; audit; outbox
  CP->>DB: COMMIT
  CP-->>UI: 202 Accepted {transition_id}
  ORC->>DB: claim outbox row (SKIP LOCKED)
  ORC->>FS: PATCH segment percentage
  FS-->>ORC: 200
  ORC->>FS: GET read-back
  FS-->>ORC: observed
  ORC->>DB: verification + stage=active + audit + outbox
  UI->>CP: GET /releases/{id} (poll or SSE-free refresh)
```

The UI treats commands as accepted, not completed, and reflects the stage state from subsequent reads. See [frontend-api-integration](../04-frontend/frontend-api-integration.md).

## Failure compensation

| Failure point | Compensation |
| --- | --- |
| CP crash after commit | Outbox row remains; relay retries |
| ORC crash mid-write | Operation row left `in_flight`; lease expires; recovery reconciles provider before retry |
| Provider 5xx | Bounded retry with jitter; then `failed` + pause |
| Provider timeout (ambiguous) | Never blind retry: reconcile (GET) first; if state matches desired → treat as applied |
| Verification mismatch | Retry apply up to 3; then `verification_failed`, pause, alert |
| Email failure | Outbox retry; approval remains valid and visible in-app |

## Multi-tenancy in the flow

- Control Plane resolves `organization_id` from membership, never from a client-supplied id.
- All events carry `organization_id` so async consumers never need a second lookup for scoping.
- Orchestrator loads the release by id **and** organisation from the event, rejecting mismatch as `tenant.mismatch`.

## Dependencies

[architecture-principles](architecture-principles.md).

## Acceptance criteria

- No endpoint performs a provider write (verified by code review rule and test).
- Every async path has a compensation row in the failure table.
- Sequence diagram matches [service-communication](service-communication.md) contract.

## Related documents

- [event-driven-architecture](event-driven-architecture.md)
- [transactional-outbox](transactional-outbox.md)
- [failure-handling](failure-handling.md)
