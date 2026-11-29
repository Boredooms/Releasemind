# Service Boundaries

## Purpose

Give an unambiguous ownership table: for each capability, which service owns it, which routes it exposes, which tables it writes and which events it emits.

## Scope

Capability ownership. Internal design is per-service in [03-backend](../03-backend/control-plane-service.md).

## Ownership matrix

| Capability | Owner | Routes | Writes | Emits |
| --- | --- | --- | --- | --- |
| Session verification | control-plane | all `/api/v1/*` | users (upsert) | — |
| Organisation & membership | control-plane | `/me`, `/organizations*` | organizations, memberships, membership_invitations | `organization.member.invited` |
| Projects | control-plane | `/projects*` | projects | `project.created` |
| Integrations (config) | control-plane | `/integrations*` | integrations | `integration.connected`, `integration.deleted` |
| API keys | control-plane | `/projects/{id}/api-keys` | api_keys | — |
| Release authoring | control-plane | `/releases` (POST/GET), `/releases/{id}/analyze` | releases, release_flags, rollout_stages, release_policies | `release.created`, `release.analysis.requested` |
| Release commands | control-plane | `/releases/{id}/start|advance|pause|resume|rollback` | releases (status only via guarded transition) | `release.command.issued` |
| Approvals | control-plane | `/approvals*`, `/releases/{id}/approve|reject` | approvals | `approval.requested`, `approval.decided` |
| Timeline & audit read | control-plane | `/releases/{id}/timeline`, `/audit-logs` | — | — |
| Flags read-through | control-plane | `/projects/{id}/flags|segments` | — | — |
| Provider write & verify | release-orchestrator | — (worker) | releases, rollout_stages, release_operations, release_decisions | `flagsmith.override.updated`, `flagsmith.state.verified` |
| Guardrail evaluation | release-orchestrator | `/internal/decisions/evaluate` | release_decisions | `guardrail.evaluated` |
| GitHub webhooks | integration-ingress | `POST /webhooks/github` | webhook_deliveries, release_changes | `github.pull_request.received` |
| Flagsmith webhooks (if enabled) | integration-ingress | `POST /webhooks/flagsmith` | webhook_deliveries | `flagsmith.changed` |
| Telemetry ingest | telemetry-engine | `/api/v1/telemetry/events|batches` | telemetry_events | `telemetry.batch.accepted` |
| Aggregation | telemetry-engine | `/releases/{id}/telemetry`, `/health` | telemetry_windows | `telemetry.window.completed` |
| Drift reconcile | maintenance-worker | — | integration_drift, releases (pause) | `drift.detected` |
| Email | maintenance-worker | — | notification_attempts | `notification.sent` |
| Expiry sweeps | maintenance-worker | — | approvals (status) | `approval.expired` |
| Outbox relay | maintenance-worker + per-service | — | outbox_events | — |

## What each service must NOT do

| Service | Forbidden |
| --- | --- |
| control-plane | Provider writes; aggregating telemetry; sending email directly |
| integration-ingress | Business decisions; release state changes |
| telemetry-engine | Deciding pass/block (only computes metrics) |
| release-orchestrator | Serving UI routes; creating releases |
| maintenance-worker | Mutating release status other than documented pause-on-drift |

Rationale: the orchestrator is the only component allowed to change exposure, so the blast radius of a bug is one place.

## Boundary diagram

```mermaid
flowchart LR
  UI[Web] --> CP[Control Plane]
  GH[GitHub] --> IN[Ingress]
  APP[Customer app] --> TE[Telemetry]
  CP -->|outbox| ORC[Orchestrator]
  IN -->|outbox| CP
  TE -->|outbox| ORC
  ORC -->|Flagsmith| FS[(Flagsmith)]
  MW[Maintenance] -->|outbox| CP
  MW -->|outbox| ORC
```

## Change rule

Adding a capability requires updating this table, the relevant service document, the API document and at least one test. See [architecture-decision-process](../00-governance/architecture-decision-process.md).

## Dependencies

[microservices-architecture](microservices-architecture.md).

## Acceptance criteria

- No route appears under two owners.
- Every event in [event-driven-architecture](event-driven-architecture.md) has exactly one producer here.

## Related documents

- [service-communication](service-communication.md)
- [api-overview](../05-api/api-overview.md)
