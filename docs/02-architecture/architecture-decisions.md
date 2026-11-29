# Architecture Decisions

## Purpose

Provide a one-page map of the accepted architecture decisions, their consequence in one line, and where they are enforced.

## Scope

Summary only. The authoritative records are in [adr/](../adr/README.md).

## Decision summary

| ADR | Decision | One-line consequence | Enforced by |
| --- | --- | --- | --- |
| [001](../adr/adr-001-rust-backend.md) | Rust backend | Typed domain, single binary per service | workspace layout |
| [002](../adr/adr-002-react-typescript-frontend.md) | React + TypeScript + Vite | SPA, typed API client | `apps/web` |
| [003](../adr/adr-003-axum.md) | Axum as HTTP framework | Tower middleware, shared router patterns | `crates/api` |
| [004](../adr/adr-004-supabase-postgresql.md) | Supabase managed PostgreSQL | Connection string + pooler, no Supabase auth | `DATABASE_URL` |
| [005](../adr/adr-005-upstash-redis.md) | Upstash Redis | TLS cache/locks only | `crates/cache` |
| [006](../adr/adr-006-clerk-authentication.md) | Clerk authentication | JWKS verification, local RBAC | `crates/auth` |
| [007](../adr/adr-007-flagsmith-boundary.md) | Flagsmith as control plane | No local evaluation engine | `crates/integrations/flagsmith` |
| [008](../adr/adr-008-github-app.md) | GitHub App | Installation-scoped access, HMAC webhooks | ingress |
| [009](../adr/adr-009-postgresql-transactional-outbox.md) | Outbox instead of broker | At-least-once, idempotent consumers | `outbox_events` |
| [010](../adr/adr-010-microservice-boundaries.md) | Five services | Coarse split, one DB | `services/*` |
| [011](../adr/adr-011-vercel-frontend-deployment.md) | Vercel hosting | SPA rewrite, preview deploys | `vercel.json` |
| [012](../adr/adr-012-render-backend-deployment.md) | Render backend | Docker services + workers | `render.yaml` |
| [013](../adr/adr-013-shared-database-ownership.md) | Shared DB, logical ownership | One schema, table owners | ownership table |
| [014](../adr/adr-014-opentelemetry.md) | OpenTelemetry | OTLP export, trace propagation | `crates/observability` |
| [015](../adr/adr-015-tenant-isolation-strategy.md) | Shared schema + RLS | `organization_id` everywhere | migrations + tests |
| [016](../adr/adr-016-release-state-machine.md) | Explicit state machine | Illegal transitions rejected | `crates/domain` |
| [017](../adr/adr-017-deterministic-guardrail-engine.md) | Deterministic guardrails | No AI in decision path | `policy-engine` |
| [018](../adr/adr-018-approval-and-rollback-policies.md) | Approval + rollback policy | Single-use approvals, policy rollback | orchestrator |
| [019](../adr/adr-019-synthetic-telemetry-strategy.md) | Labelled synthetic data | `source` field, excluded by default | telemetry |
| [020](../adr/adr-020-ai-analysis-boundaries.md) | AI limited to explanation | Never authorises | review rule |

## Decisions pending

| Topic | Status | Blocking |
| --- | --- | --- |
| TanStack Router vs React Router | Proposed — recommendation TanStack Router | frontend routing |
| Supabase pooler mode (transaction vs session) | Proposed — transaction for app, session for migrations | migrations |
| Retention for `audit_logs` | Proposed 24 months | compliance |
| Whether Flagsmith webhooks are used in v1 | Proposed: no, polling only | ingress scope |

Tracked in [open-questions](../15-implementation/open-questions.md).

## Reading order for new engineers

1. This page.
2. [architecture-principles](architecture-principles.md).
3. The ADR for the area you touch.
4. The service document.
5. The API and database documents for your change.

## Dependencies

[architecture-decision-process](../00-governance/architecture-decision-process.md).

## Acceptance criteria

- Table row count equals the number of ADR files.
- No decision is described as "accepted" here while its ADR says `Proposed`.

## Related documents

- [adr/README.md](../adr/README.md)
- [service-boundaries](service-boundaries.md)
