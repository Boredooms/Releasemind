# ADR-010: Five services split by responsibility, not by entity

## Status

Accepted — 2026-11-28.

## Context

The system has distinct workloads: user-facing CRUD, unauthenticated webhook ingestion, long-running provider orchestration, high-volume telemetry ingest, and scheduled maintenance. A monolith would be simpler to deploy but couples failure modes and scaling.

## Decision

Five deployables: control-plane (API), integration-ingress (webhooks), release-orchestrator (provider writes + verification), telemetry-engine (ingest + aggregation), maintenance-worker (scheduled jobs). All share one database and shared crates; they communicate through the database (outbox, tables) rather than synchronous calls for state changes.

## Rationale

- Different scaling and exposure profiles (ingest is public and hot; orchestrator has no HTTP).
- Failure isolation: webhook floods cannot starve the API.
- Deployment independence for risky paths.
- One database avoids distributed transactions.

## Consequences

| Positive | Negative |
| --- | --- |
| Isolation and right-sized scaling | five deployables to operate |
| Clear ownership per table | shared DB requires ownership discipline |
| Independent deploy cadence | more configuration and env vars |

Boundaries are enforced by the ownership table in [service-boundaries](../02-architecture/service-boundaries.md): a service writes only its tables.

Rejected: monolith (couples ingest to API availability), many small services per entity (overhead without benefit).

## Related

- [service-boundaries](../02-architecture/service-boundaries.md)
- [ADR-013](adr-013-shared-database-ownership.md)
