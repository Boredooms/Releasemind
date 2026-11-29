# MVP Definition

## Purpose

Define the smallest complete product that proves the ReleaseMind thesis end to end, with an explicit acceptance gate.

## Scope

MVP contents, demo script, and what is deliberately deferred.

## MVP thesis

> A release can advance from 1 % to 10 % only because attributed telemetry passed deterministic guardrails **and** an authorised human approved the transition **and** the real Flagsmith configuration was updated and verified by read-back.

## MVP capability set

| # | Capability | Proves |
| --- | --- | --- |
| 1 | Clerk sign-in, organisation, project | Tenancy and identity |
| 2 | Flagsmith connect + feature/segment discovery | Real provider integration |
| 3 | GitHub App connect + PR ingest + risk score | Change context |
| 4 | Release creation with 6 stages | Lifecycle model |
| 5 | Start at 1 % with verified segment write | Real progressive delivery |
| 6 | Synthetic telemetry generator + ingest + windows | Evidence pipeline |
| 7 | Guardrail evaluation (`PASS`/`BLOCK`/`UNKNOWN`) | Deterministic decisions |
| 8 | Approval request, email, approve, single use | Governance |
| 9 | 10 % stage applied + read-back + identity probes | Verification |
| 10 | Regression window → `BLOCK` → pause | Safety |
| 11 | Approval-controlled rollback | Reversibility |
| 12 | Timeline + audit + autopsy report | Evidence retention |
| 13 | Health checks, traces, uptime monitor | Operability |

## Demo script (acceptance)

1. Sign in with GitHub via Clerk; create organisation `PayFlow Labs`.
2. Create project `PayFlow`, connect Flagsmith project `ReleaseMind` environment `Production`.
3. Connect GitHub repo; import PR `#142 Payment Engine V2`.
4. Create release with stages 1, 5, 10, 25, 50, 100 and default policy.
5. Analyse: risk `high`, affected paths shown, rules version displayed.
6. Start release → orchestrator writes segment `payment_v2_canary` to 1 % and verifies.
7. Generate 1,000 synthetic healthy events (`source=synthetic` badge visible).
8. Window completes → `PASS` with per-check values.
9. Propose 10 % → approval email → approver approves with reason.
10. Orchestrator writes 10 %, reads back, runs 10 identity probes → `10% verified`.
11. Generate regression window (2.4 % failure, P95 620 ms) → `BLOCK` → release paused.
12. Request rollback → approve → provider reverted to 1 % (or disabled per policy) → verified.
13. Open Autopsy → correlated timeline and report; export audit CSV.

## MVP non-functional floor

- Health endpoints green, traces exported, one uptime monitor per service.
- p95 read latency within NFR-01 under scripted load.
- Zero unverified provider writes recorded as applied.

## Deferred from MVP

Experiments, Release Memory full similarity, AI explanations, Slack, multi-provider flags, billing, SSO, self-hosting.

## Dependencies

[product-scope](product-scope.md), [acceptance-criteria](acceptance-criteria.md).

## Acceptance criteria

- All 13 capabilities demonstrable in one continuous session.
- Demo runs against real Flagsmith, with only telemetry flagged synthetic.
- Rollback proven, not just described.

## Related documents

- [mvp-acceptance-plan](../15-implementation/mvp-acceptance-plan.md)
- [end-to-end-testing](../11-testing/end-to-end-testing.md)
- [synthetic-telemetry](../09-observability/synthetic-telemetry.md)
