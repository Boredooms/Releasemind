# Microservices Architecture

## Purpose

Justify the five-service split, define what is shared and what is isolated, and prevent both over-fragmentation and accidental monolith coupling.

## Scope

Service topology and sharing policy. Contracts in [service-communication](service-communication.md).

## Why five services

| Driver | Consequence |
| --- | --- |
| Different scaling profiles (ingest is bursty, orchestrator is steady) | Separate processes |
| Different failure domains (a webhook flood must not delay approvals) | Separate processes |
| Different secrets (ingress needs GitHub key, orchestrator needs Flagsmith token) | Least privilege per process |
| Different runtime shapes (HTTP vs worker) | Separate start commands and health policies |

Counter-driver: operational cost. Therefore services are **coarse** — no per-entity services, no separate read/write services.

## Shared vs isolated

| Shared (crates) | Isolated (per service) |
| --- | --- |
| Domain types and state machine | Router composition and DTOs |
| Repository implementations | Env configuration struct |
| Auth/verification | Startup and shutdown sequence |
| Outbox publisher | Consumer subscriptions |
| OTel setup | Service-specific spans/attributes |
| Error taxonomy | HTTP error mapping |

Shared **code** is allowed; shared **runtime state** is not. No in-memory cache is shared between services except Redis.

## Database ownership

One PostgreSQL database, logical ownership per table:

| Table group | Writer | Readers |
| --- | --- | --- |
| organisations, users, memberships, invitations | control-plane | all |
| projects, integrations, api_keys | control-plane | orchestrator (read), telemetry (read) |
| releases, release_flags, rollout_stages, release_policies | control-plane (create/edit), orchestrator (state) | all |
| approvals | control-plane (create/decide) | orchestrator (consume) |
| telemetry_events, telemetry_windows | telemetry-engine | control-plane, orchestrator |
| release_decisions | orchestrator | control-plane |
| incidents, autopsy_reports | control-plane, orchestrator | control-plane |
| audit_logs | all (append) | control-plane |
| outbox_events | all (append), all (claim) | all |
| background_jobs | all (append), maintenance (claim) | maintenance |

Rule: only the owning service may `UPDATE` a table's domain columns. Others use repositories that expose intent-named functions (`mark_stage_active`) rather than generic updates.

## Communication rules

| From → To | Mechanism | Allowed? |
| --- | --- | --- |
| UI → Control Plane | HTTPS | yes |
| UI → other services | — | no |
| Service → Service | outbox event, or internal HTTP with `INTERNAL_SERVICE_SECRET` | yes |
| Service → provider | HTTPS with timeout + retry | yes |
| Service → Redis | RESP over TLS | yes |
| Service → another service's database tables | only through that service's documented repository API | restricted |

## Anti-patterns explicitly forbidden

1. Two services writing the same status column.
2. Orchestrator calling Control Plane HTTP for data it can read.
3. Synchronous chains longer than one hop for a user request.
4. Shared mutable in-memory state.
5. One service importing another service's `main` or router.

## Evolution path

If telemetry volume grows: split window aggregation into its own worker and add a time-series store (ADR required). If outbox lag grows: shard consumers by `organization_id`. If GitHub volume grows: dedicated ingress pool. Each path is a scaling change, not a redesign.

## Dependencies

[service-boundaries](service-boundaries.md), [ADR-010](../adr/adr-010-microservice-boundaries.md).

## Acceptance criteria

- Table ownership table matches [database-overview](../06-database/database-overview.md).
- Lint rule (future) forbids cross-service crate imports outside `crates/*` shared list.

## Related documents

- [service-communication](service-communication.md)
- [event-driven-architecture](event-driven-architecture.md)
- [scalability-strategy](scalability-strategy.md)
