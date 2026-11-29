# ReleaseMind — Engineering Documentation

**Deploy with confidence. Release with evidence.**

ReleaseMind is a release intelligence and progressive delivery platform. Flagsmith remains the external feature-management control plane; ReleaseMind owns release lifecycle, policy enforcement, telemetry evidence, approvals, verification and audit history.

This directory is the **single source of truth** for the platform. It is written to be implementation-ready: a separate team — human or AI — can build the product from these documents without making new architectural decisions.

> **Status:** specification. No application code, migrations, or provider accounts are created in this phase. See [product-scope](01-product/product-scope.md).

## Reading order

1. [Documentation standards](00-governance/documentation-standards.md) and [glossary](00-governance/glossary.md)
2. [Product overview](01-product/product-overview.md) and [MVP definition](01-product/mvp-definition.md)
3. [Architecture principles](02-architecture/architecture-principles.md) and [system overview](02-architecture/system-overview.md)
4. [ADR register](adr/README.md)
5. Then the stream relevant to your task (backend, frontend, database, API, integrations, deployment).

## Sections

| Section | Contents |
| --- | --- |
| [00 — Governance](00-governance/documentation-standards.md) | Standards, versioning, ADR process, glossary, source-of-truth policy |
| [01 — Product](01-product/product-overview.md) | Vision, personas, requirements, scope, MVP, roadmap |
| [02 — Architecture](02-architecture/system-overview.md) | Container, service, eventing, tenancy, resilience, deployment topology |
| [03 — Backend](03-backend/rust-workspace.md) | Rust workspace, crates, five services, API standards, reliability |
| [04 — Frontend](04-frontend/frontend-architecture.md) | Architecture, design system, routes, screen specifications |
| [05 — API](05-api/api-overview.md) | Contract standards and every ReleaseMind route |
| [06 — Database](06-database/database-overview.md) | PostgreSQL schema, indexes, migrations, RLS, retention |
| [07 — Integrations](07-integrations/integrations-overview.md) | Flagsmith, GitHub, Clerk, Supabase, Upstash, Resend, Observability |
| [08 — Release domain](08-release-management/release-lifecycle.md) | State machine, guardrails, approvals, rollback, recovery |
| [09 — Observability](09-observability/observability-overview.md) | Telemetry contracts, metric math, tracing, alerting |
| [10 — Security](10-security/security-overview.md) | Threat model, tenancy, secrets, webhooks, supply chain |
| [11 — Testing](11-testing/testing-strategy.md) | Test pyramid, scenarios, fixtures, mocks |
| [12 — Deployment](12-deployment/deployment-overview.md) | Vercel, Render, Supabase, Upstash, Clerk, Flagsmith, CI/CD |
| [13 — AI agents](13-ai-agents/ai-agent-development-policy.md) | Agent policy, workflows, role profiles |
| [14 — Operations](14-operations/operational-overview.md) | Runbooks, DR, SLOs, cost |
| [15 — Implementation](15-implementation/implementation-overview.md) | Phases, milestones, risks, open questions |
| [ADR](adr/README.md) | 20 architecture decision records |

## Master index

Every file, with purpose, is listed in [documentation-index.md](00-governance/documentation-index.md).

## Non-negotiable invariants

- PostgreSQL is the durable source of truth. Redis is cache, rate limiting and short-lived coordination only.
- Flagsmith owns feature state and targeting. ReleaseMind never re-implements flag evaluation as a product feature.
- Every critical transition is deterministic and audited. AI never authorises a rollout.
- Missing telemetry is `UNKNOWN`, never `HEALTHY`.
- All tenant data is organisation-scoped; every query carries `organization_id`.
- External writes are verified by read-back before being recorded as applied.

## Convention used across documents

Each document carries **Purpose**, **Scope**, **Architectural context** where relevant, **Dependencies**, and closes with **Acceptance criteria** and **Related documents**. Links are relative Markdown paths.
