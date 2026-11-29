# Product Scope

## Purpose

Fix what is in and out of the first implementation, and why, so scope does not drift during the build.

## Scope

Scope boundaries and stack decision conflicts resolved here.

## In scope (MVP + demo)

| Area | Included |
| --- | --- |
| Identity | Clerk sign-in (email, GitHub, Google), organisations, six roles, invitations |
| Projects | CRUD, GitHub repository mapping, Flagsmith project/environment mapping |
| Releases | Create, analyse, stages 1–100, start, advance, pause, resume, rollback, kill switch |
| Flagsmith | Real Management API read/write, segments, percentage splits, read-back verification, drift detection, identity probes |
| GitHub | GitHub App, webhook verification, PR/commit ingestion, deterministic risk scoring |
| Telemetry | REST ingest, batch ingest, attribution, windowed aggregation, P50/P95/P99, error and failure rates |
| Guardrails | Deterministic evaluation, `PASS`/`BLOCK`/`UNKNOWN`, per-stage overrides |
| Approvals | Request, approve, reject, expire, single use, email notification |
| Audit | Append-only audit log, release timeline, CSV export |
| Incidents | Incident record, correlation, autopsy report, release memory similarity |
| Ops | Health checks, structured logs, OTel traces/metrics, uptime monitors, alerting |

## Explicitly out of scope (v1)

| Excluded | Reason |
| --- | --- |
| Building a flag evaluation engine | Flagsmith owns evaluation (ADR-007) |
| Multi-provider flag adapters (LaunchDarkly, Unleash) | Interface exists; only Flagsmith implemented |
| Kafka / RabbitMQ / ClickHouse / Kubernetes | Prohibited without ADR (ADR-009, architecture principles) |
| Autonomous rollout without approval | Violates principle 6 |
| Experiment statistical significance engine | v1 shows comparative metrics only |
| Billing, subscriptions, usage metering | Demo product; documented as roadmap |
| Native mobile apps | Web only |
| SSO/SAML beyond Clerk's OAuth providers | Clerk plan-dependent |
| Data residency guarantees | Provider-region dependent |
| Slack/Teams notifications | Roadmap; Resend email only |

## Stack decisions and conflict resolution

The product brief supplied to this documentation set contained two conflicting infrastructure lists. This documentation follows the **fixed baseline in the master specification** and records the alternative as an ADR:

| Concern | Adopted | Alternative (documented, not adopted) |
| --- | --- | --- |
| PostgreSQL | Supabase (managed PostgreSQL) | Neon |
| Frontend hosting | Vercel | Cloudflare Pages |
| Backend hosting | Render | — |
| Redis | Upstash | — |
| Auth | Clerk | — |

Rationale: the master specification fixes Supabase and Vercel; see [ADR-004](../adr/adr-004-supabase-postgresql.md) and [ADR-011](../adr/adr-011-vercel-frontend-deployment.md). Migrating to Neon/Cloudflare later is supported because the only coupling is the connection string and the static build output.

A second conflict: one demo section described a FastAPI backend. The backend is **Rust + Axum only**. That section is superseded — recorded in [open-questions](../15-implementation/open-questions.md) Q-01.

## Scope guardrails

- No new deployable service without an ADR.
- No new table without a schema document update.
- No route without an entry in [05-api](../05-api/api-overview.md).
- No provider claim without a verification date.

## Dependencies

[product-overview](product-overview.md), [mvp-definition](mvp-definition.md).

## Acceptance criteria

- Every MVP item is represented in [implementation-phases](../15-implementation/implementation-phases.md).
- No out-of-scope item appears in a milestone.

## Related documents

- [mvp-definition](mvp-definition.md)
- [product-roadmap](product-roadmap.md)
- [open-questions](../15-implementation/open-questions.md)
