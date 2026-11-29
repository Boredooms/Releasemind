# ADR-013: One database, explicit table ownership

## Status

Accepted — 2026-11-28.

## Context

Five services could each own a schema/database (microservice purity) or share one. Releases, stages, decisions and telemetry are tightly related; cross-service queries are common for the product's evidence views.

## Decision

One PostgreSQL database per environment. Each table has exactly one **writing** service, documented in [service-boundaries](../02-architecture/service-boundaries.md). Other services read freely through their own repositories; state changes cross services only via outbox events or explicit job claims.

## Rationale

- Avoids distributed transactions and eventual-consistency bugs in evidence calculations.
- Evidence views join releases, stages, windows and decisions naturally.
- Operationally simple: one backup, one migration stream, one connection budget.
- Ownership discipline prevents the classic "everyone writes everything" decay.

## Consequences

| Positive | Negative |
| --- | --- |
| Simple consistency and reporting | schema changes are shared-surface changes |
| One backup/migration path | a bad migration affects all services |
| Fast joins for evidence | team must respect ownership |

Enforcement: code review against the ownership table; repositories are per-service; migrations reviewed by the database owner.

Rejected: database per service (join complexity, distributed consistency), schema per service in one DB (better isolation but more migration machinery than v1 needs).

## Related

- [service-boundaries](../02-architecture/service-boundaries.md)
- [ADR-010](adr-010-microservice-boundaries.md)
