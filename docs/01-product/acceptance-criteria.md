# Acceptance Criteria

## Purpose

Provide the checkable definition of done for the product, the MVP gate, and per-area acceptance used by QA and by coding agents.

## Scope

Product-level and MVP acceptance. Detailed test scenarios are in [11-testing](../11-testing/testing-strategy.md).

## Global definition of done (any change)

1. Behaviour matches the relevant FR and the API/database documents.
2. Rust: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` pass for touched crates.
3. Frontend: `tsc --noEmit`, `eslint`, `vitest` pass for touched areas.
4. No new secret, no new provider claim without verification date.
5. Docs updated where a contract changed; links resolve.
6. Audit and outbox rows written for every state change.

## MVP acceptance gate

| # | Criterion | Evidence |
| --- | --- | --- |
| A1 | Sign-in, org, project, role resolution work for two accounts | E2E run, tenant isolation test |
| A2 | Flagsmith connect validates token and lists features/segments | Integration test against live project |
| A3 | Release creation produces ordered stages and persisted policy snapshot | DB assertion |
| A4 | Start writes 1 % and verification passes with 10 probes | Provider read-back shown in UI |
| A5 | Healthy window yields `PASS` with per-check actual vs threshold | Decision record |
| A6 | 10 % requires approval; approving twice is impossible | Concurrent approval test |
| A7 | 10 % write verified; observed equals desired | Verification record |
| A8 | Regression window yields `BLOCK` and pauses without provider write | Decision + audit |
| A9 | Rollback requires approval per policy and ends verified | Verification record |
| A10 | Timeline and audit reconstruct the whole session | Timeline API output |
| A11 | Missing telemetry produces `UNKNOWN`, never `PASS` | Scenario test |
| A12 | Cross-tenant access returns 404 for every resource type | Security test matrix |
| A13 | Worker crash during apply recovers without duplicate exposure change | Chaos test |
| A14 | Health endpoints verified by uptime monitor | Better Stack screenshot/monitor list |
| A15 | Zero plaintext secrets in DB, logs or client bundle | Secret scan + grep |

## Per-area acceptance

| Area | Must demonstrate |
| --- | --- |
| Backend | Typed errors, idempotency, bounded retries, graceful shutdown, readiness reflecting DB |
| Database | Migrations forward-only, RLS or query-scope enforced, indexes cover list queries |
| Frontend | Loading/empty/error/permission states, keyboard operation, no layout shift on data load |
| Integrations | Signature verification, timeout, retry, read-back, drift detection |
| Observability | Trace propagates across services, correlation id in audit, alert fires on synthetic failure |
| Security | Threat model entries each mapped to a control and a test |

## Failure acceptance (must be refused, not degraded)

- Advance without PASS → rejected.
- Advance with expired approval → rejected.
- Provider write marked applied without read-back → impossible by schema (`verified_at` required).
- Telemetry from `source=synthetic` counted in a production guardrail unless explicitly enabled.
- `viewer` performing a write → 403.

## Dependencies

[mvp-definition](mvp-definition.md).

## Acceptance criteria

- Gate rows A1–A15 have a named owner at milestone review.
- Any failed row blocks the milestone, regardless of other progress.

## Related documents

- [mvp-acceptance-plan](../15-implementation/mvp-acceptance-plan.md)
- [acceptance-testing](../11-testing/acceptance-testing.md)
- [production-readiness-checklist](../12-deployment/production-readiness-checklist.md)
