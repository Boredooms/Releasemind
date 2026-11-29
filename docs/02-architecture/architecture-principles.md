# Architecture Principles

## Purpose

State the twenty governing principles and how each one is enforced in code, schema or process. Principles without enforcement are documentation theatre.

## Scope

Applies to every service, table, endpoint and UI surface.

## Principles and enforcement

| # | Principle | Enforcement mechanism |
| --- | --- | --- |
| 1 | PostgreSQL is the durable source of truth | All state in Postgres; Redis keys are derived and expiring |
| 2 | Redis is never the only store for critical events | Outbox table; Redis failure cannot lose a transition |
| 3 | Flagsmith owns flag state and targeting | No local evaluation engine; `observed_state` is a cache |
| 4 | ReleaseMind owns release lifecycle and decision history | `releases`, `release_decisions`, `audit_logs` |
| 5 | Critical transitions are deterministic | Pure functions in `crates/domain`; input hash stored |
| 6 | AI never authorises rollout | No AI call inside the policy path; code review + tests forbid it |
| 7 | External operations are verifiable | Read-back before `applied`; `verified_at` required |
| 8 | All transitions are auditable | Repository helper writes audit in same transaction |
| 9 | Tenant data is organisation-scoped | `organization_id` NOT NULL on tenant tables; scoped queries; RLS |
| 10 | Critical operations are idempotent | `Idempotency-Key` + operation keys |
| 11 | External calls have timeouts | Central HTTP client: 5 s connect, 10 s request default |
| 12 | Retries use bounded backoff with jitter | `RetryPolicy { max: 3, base: 250ms, cap: 5s, jitter: full }` |
| 13 | Services shut down gracefully | SIGTERM → stop accepting → drain 25 s → exit |
| 14 | Public endpoints are authenticated | Router-level auth layer; `/health/*` exempt |
| 15 | Webhooks are signature-verified | HMAC compare before parsing |
| 16 | Secrets never reach the frontend | Server-only env; CI greps bundle for known prefixes |
| 17 | Missing telemetry is not healthy | `UNKNOWN` decision; sufficiency gate |
| 18 | Migrations are version-controlled | SQLx timestamped migrations, forward-only |
| 19 | Observability is designed in | OTel spans on every request, DB and provider call |
| 20 | Deployments have health checks and rollback plans | `/health/ready` gate; documented rollback per service |

## Prohibited technologies (without ADR)

Kubernetes, Kafka, RabbitMQ, ClickHouse, Elasticsearch, additional managed databases, service mesh, GraphQL federation.

Justification required in an ADR must include: measured bottleneck, cost model, operational owner, rollback plan.

## Decision hierarchy

```mermaid
flowchart TD
  A[Product invariant] --> B[Architecture principle]
  B --> C[ADR]
  C --> D[Service specification]
  D --> E[Code]
  E --> F[Test proving the invariant]
```

When code needs to violate a principle, the correct path is: new ADR → amended principle → changed spec → code. Never the reverse.

## Tensions resolved explicitly

| Tension | Resolution |
| --- | --- |
| Microservices vs simplicity | Five coarse services in one workspace ([ADR-010](../adr/adr-010-microservice-boundaries.md)) |
| Eventing vs broker complexity | Transactional outbox + SKIP LOCKED consumers ([ADR-009](../adr/adr-009-postgresql-transactional-outbox.md)) |
| Provider truth vs local speed | Cache with TTL; reconcile every 15 min |
| Autonomy vs safety | Approval required for every protected stage (default `auto_advance=false`) |
| Observability cost vs depth | Sampling policy in [observability-cost-control](../09-observability/observability-cost-control.md) |

## Dependencies

None — this is a governing document.

## Acceptance criteria

- Each principle has at least one automated or reviewable enforcement.
- A PR that violates a principle without an ADR is rejected in review.

## Related documents

- [architecture-decisions](architecture-decisions.md)
- [../adr/README.md](../adr/README.md)
- [source-of-truth-policy](../00-governance/source-of-truth-policy.md)
