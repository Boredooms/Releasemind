# Architecture Decision Records

## Purpose

Index every ADR with its decision in one line.

## Scope

All architectural decisions.

## Records

| ID | Title | Decision | Status |
| --- | --- | --- | --- |
| [ADR-001](adr-001-rust-backend.md) | Rust backend with Axum | Rust workspace for all services | Accepted |
| [ADR-002](adr-002-react-typescript-frontend.md) | React + TS + Vite | Static SPA with TanStack Query | Accepted |
| [ADR-003](adr-003-axum.md) | Axum HTTP framework | Axum + Tower + SQLx | Accepted |
| [ADR-004](adr-004-supabase-postgresql.md) | Supabase PostgreSQL | Managed Postgres, SQL only | Accepted |
| [ADR-005](adr-005-upstash-redis.md) | Upstash Redis | Rate limits and ephemeral coordination only | Accepted |
| [ADR-006](adr-006-clerk-authentication.md) | Clerk authentication | Identity from Clerk, authorisation local | Accepted |
| [ADR-007](adr-007-flagsmith-boundary.md) | Flagsmith boundary | Provider owns flags; we verify | Accepted |
| [ADR-008](adr-008-github-app.md) | GitHub App | Installation-scoped read access | Accepted |
| [ADR-009](adr-009-postgresql-transactional-outbox.md) | Transactional outbox | State + intent in one transaction | Accepted |
| [ADR-010](adr-010-microservice-boundaries.md) | Microservice boundaries | Five services by responsibility | Accepted |
| [ADR-011](adr-011-vercel-frontend-deployment.md) | Vercel frontend | Preview/rollback workflow | Accepted |
| [ADR-012](adr-012-render-backend-deployment.md) | Render backend | Web services + background workers | Accepted |
| [ADR-013](adr-013-shared-database-ownership.md) | Shared database ownership | One DB, one writer per table | Accepted |
| [ADR-014](adr-014-opentelemetry.md) | OpenTelemetry | Vendor-neutral instrumentation | Accepted |
| [ADR-015](adr-015-tenant-isolation-strategy.md) | Tenant isolation | Scope + composite FK + RLS | Accepted |
| [ADR-016](adr-016-release-state-machine.md) | Release state machine | Explicit transitions, verified | Accepted |
| [ADR-017](adr-017-deterministic-guardrail-engine.md) | Guardrail engine | Deterministic thresholds, `unknown` first-class | Accepted |
| [ADR-018](adr-018-approval-and-rollback-policies.md) | Approval and rollback | Bound, expiring approvals; verified rollback target | Accepted |
| [ADR-019](adr-019-synthetic-telemetry-strategy.md) | Synthetic telemetry | Labelled, refused in production decisions | Accepted |
| [ADR-020](adr-020-ai-analysis-boundaries.md) | AI analysis boundaries | Advisory only, never authoritative | Accepted |
| [ADR-021](adr-021-pass-streak-hysteresis.md) | Pass-streak hysteresis | 2 consecutive passes before auto-advance; unknown resets | Accepted |
| [ADR-022](adr-022-flagsmith-connection-flow.md) | Flagsmith connection flow | Verify live, seal, then record; no SQL setup | Accepted |
| [ADR-023](adr-023-nvidia-advisory-adapter.md) | NVIDIA advisory adapter | Aggregates only, labelled, metered | Accepted |
| [ADR-024](adr-024-github-connection-flow.md) | GitHub connection flow | GitHub App, signed webhooks, enrichment into release changes | Accepted |
| [ADR-025](adr-025-integration-ingress-placement.md) | Integration ingress placement | Separate deployable that only verifies and stores | Accepted |
| [ADR-026](adr-026-stage-one-rollback-split.md) | Stage-1 rollback split | 0 % split with read-back instead of an unverified override toggle | Accepted |
| [ADR-027](adr-027-approval-email-notifications.md) | Approval email notifications | Resend via the notifier, extra org recipients, delivery tracked | Accepted |
| [ADR-028](adr-028-ai-assisted-pull-requests.md) | AI-assisted pull requests | Model proposes, a person reviews and opens; never merged here | Accepted |
| [ADR-029](adr-029-render-free-plan-topology.md) | Render free-plan topology | One image; four web services; session pooler at runtime | Accepted |

## Template

`Status → Context → Decision → Rationale → Consequences (positive/negative) → Rejected alternatives → Related`.

## Process

Superseding an ADR: create a new record, mark the old one `Superseded by ADR-nnn`, and update references. Never rewrite accepted history. See [architecture-decision-process](../00-governance/architecture-decision-process.md).

## Related documents

- [architecture-decisions](../02-architecture/architecture-decisions.md)
