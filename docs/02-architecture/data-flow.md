# Data Flow

## Purpose

Trace data from origin to storage to display, with classification, transformation and retention at each hop.

## Scope

End-to-end data movement. Table-level detail in [06-database](../06-database/database-overview.md).

## Flow 1 — User command

```mermaid
flowchart LR
  A[Browser: typed form] -->|JSON + JWT + Idempotency-Key| B[Control Plane]
  B -->|verify JWT| C[Clerk JWKS]
  B -->|authorise| D[(memberships)]
  B -->|BEGIN| E[(releases, approvals, audit_logs, outbox_events)]
  E -->|COMMIT| F[202 response]
  E -->|outbox| G[Orchestrator]
```

Data touched: user input validated by Zod client-side and `validator` server-side; no provider secret crosses the browser boundary.

## Flow 2 — Provider write and verification

```mermaid
sequenceDiagram
  participant O as Orchestrator
  participant FS as Flagsmith
  participant DB as PostgreSQL
  O->>DB: load release, stage, policy, approval
  O->>FS: GET current segment (pre-check)
  O->>FS: PATCH segment percentage
  FS-->>O: 200 + body
  O->>FS: GET segment (read-back)
  FS-->>O: observed
  O->>FS: POST evaluate (10 probes)
  FS-->>O: flags for probes
  O->>DB: release_operations(applied, verified_at), audit, outbox
```

## Flow 3 — Telemetry

```mermaid
flowchart LR
  APP[Customer app / generator] -->|POST batch| TE[Telemetry Engine]
  TE -->|validate + dedupe| E[(telemetry_events)]
  E -->|incremental counters| W[(telemetry_windows)]
  W -->|window close| EV[guardrail.evaluated]
  EV --> ORC[Orchestrator]
```

Attribution: `release_id` + `variant` + `identity_id` hash. Unattributed events stored with `unattributed = true` and excluded from release metrics.

## Flow 4 — Webhook

```mermaid
flowchart LR
  GH[GitHub] -->|signed POST| IN[Ingress]
  IN -->|verify HMAC| V{valid?}
  V -->|no| R401[401]
  V -->|yes| D[(webhook_deliveries)]
  D --> CH[(release_changes)]
  D --> OB[(outbox)]
```

## Data classification

| Class | Examples | Storage | Display | Retention |
| --- | --- | --- | --- | --- |
| Secret | integration tokens, private keys, webhook secrets | encrypted column / env | never | until rotated |
| Personal (operator) | user email, name, external id | `users` | masked in audit (email shown to admins) | account lifetime |
| Personal (end user) | telemetry `identity_id` | hashed (SHA-256 with org salt) | never raw | 30 days |
| Business-sensitive | release names, metrics, incidents | Postgres | org members only | 180 days hot |
| Public | feature keys, percentages | Postgres | within org | lifetime |

Rule: end-user identifiers are **hashed at ingest**; raw identifiers are never persisted. Probes use synthetic identifiers only.

## Transformation rules

| Hop | Transformation | Failure handling |
| --- | --- | --- |
| Browser → API | trim, validate, coerce | 422 with field errors |
| API → DB | normalise enums, UTC timestamps, hash secrets | 500, no partial write |
| API → outbox | envelope construction | same transaction rollback |
| Ingest → events | hash identity, clamp latency, validate variant | reject event, count in `rejected` |
| Events → windows | incremental aggregation | recompute from events on mismatch |
| Provider → observed | shape mapping, normalise percentage | mismatch → drift |

## Retention summary

`telemetry_events` 30 days → aggregate; `telemetry_windows` 180 days; `audit_logs` 24 months; `outbox_events` 14 days dispatched; `webhook_deliveries` 30 days. Full table in [data-retention](../06-database/data-retention.md).

## Dependencies

[tenant-isolation](tenant-isolation.md).

## Acceptance criteria

- No raw end-user identifier is stored anywhere (test: grep DB dump for probe identity pattern).
- Every flow has a documented failure branch.
- Retention values match the database document.

## Related documents

- [authentication-flow](authentication-flow.md)
- [telemetry-ingestion](../09-observability/telemetry-ingestion.md)
- [event-attribution](../09-observability/event-attribution.md)
