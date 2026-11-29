# Repository Context

## Purpose

Give an agent the minimum context to work correctly without re-reading everything.

## Scope

Repository shape, stack, invariants.

## Shape (planned)

```text
apps/web/            React + TS + Vite frontend
services/            control-plane, integration-ingress, telemetry-engine,
                     release-orchestrator, maintenance-worker
crates/              shared: domain, db, auth, provider, telemetry, types
migrations/          SQLx migrations (numbered, expand-only)
docs/                this documentation set
tests/               load, e2e, fixtures
```

## Stack

| Layer | Choice |
| --- | --- |
| Frontend | React 18, TypeScript, Vite, Tailwind, shadcn/ui, Radix, TanStack Query, Zustand, RHF + Zod, Recharts, Motion, Lucide |
| Backend | Rust, Tokio, Axum, SQLx, Serde, Tower, Tracing, OTel, Reqwest, UUID, Chrono, Validator, thiserror/anyhow, config, Rustls |
| Data | Supabase PostgreSQL, Upstash Redis |
| Auth | Clerk |
| Flags | Flagsmith |
| Email | Resend |
| Observability | Better Stack, OTLP |
| CI/CD | GitHub Actions, Vercel, Render |

## Invariants an agent must never break

1. One active stage per release; one open release per project.
2. No stage advance without a fresh `pass` decision and verified provider state.
3. Every transition writes an audit row.
4. Tenant scoping on every query; 404 for foreign resources.
5. Missing telemetry → `unknown`, never `healthy`.
6. Synthetic data never authorises a production advance.
7. Thresholds cannot loosen after a release starts.
8. Outbox, not Redis, carries cross-service work.

## Canonical example data

Org `PayFlow` → project `proj_payflow` → release `Payment Engine V2` (`rel_payments_v2_001`) → feature `release_payment_v2` → segment `payment_v2_canary` → stages 1/5/10/25/50/100 %.

Healthy: 99.2 % success, 0.8 % failure, P95 280 ms, 1 000 samples. Regression: 2.4 % failure, P95 620 ms.

## Where to look

| Question | Document |
| --- | --- |
| Route list | [api-overview](../05-api/api-overview.md) |
| Table columns | [database-overview](../06-database/database-overview.md) |
| Error codes | [api-errors](../05-api/api-errors.md) |
| Transitions | [release-state-machine](../08-release-management/release-state-machine.md) |
| Design tokens | [design-tokens](../04-frontend/design-tokens.md) |

## Related documents

- [documentation-index](../00-governance/documentation-index.md)
