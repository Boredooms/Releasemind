# Architecture Risks

## Purpose

Record architectural risks with likelihood, impact, early indicator and mitigation, so reviews address them before they become incidents.

## Scope

Architecture-level risks. Delivery risks live in [risk-register](../15-implementation/risk-register.md).

## Risk register

| ID | Risk | Likelihood | Impact | Indicator | Mitigation |
| --- | --- | --- | --- | --- | --- |
| AR-01 | Flagsmith API schema change breaks adapter | Medium | High | adapter contract test fails; 4xx on write | contract tests against pinned API version, adapter isolation, version detection |
| AR-02 | Percentage-split semantics differ from assumption (identity hashing) | Medium | High | probes inside/outside mismatch | probe-based verification; documented in [flagsmith-rollout](../07-integrations/flagsmith-rollout.md) |
| AR-03 | Ambiguous provider timeout causes duplicate exposure change | Medium | Medium | reconcile finds unexpected state | reconcile-before-retry; operation keys |
| AR-04 | Outbox lag under burst | Low | Medium | lag metric | consumer scale, dead-letter alert |
| AR-05 | Advisory lock contention across releases | Low | Medium | queue time | per-release lock, requeue with jitter |
| AR-06 | Telemetry volume overwhelms Postgres | Medium | High | table size, p95 query | partitioning plan, retention |
| AR-07 | Free-tier sleep breaks demo reliability | High | Medium | cold start > 30 s | warm-up job; documented limitation |
| AR-08 | Clerk JWKS outage blocks sign-in | Low | High | auth errors | stale cache, retry, status banner |
| AR-09 | RLS misconfiguration hides legitimate data | Low | High | empty result sets after deploy | RLS test suite, staging soak |
| AR-10 | Secret leakage through logs | Medium | Critical | scanner alert | redaction layer, no payload logging |
| AR-11 | Single-region outage | Low | High | provider status | documented restore, RTO 60 min |
| AR-12 | Drift detection false positives annoy users | Medium | Low | drift churn | require verifiable diff + no matching audit before alerting |
| AR-13 | Approval bypass via race | Low | Critical | two consumptions | row lock + unique constraint |
| AR-14 | Provider rate limits throttle orchestration | Medium | Medium | 429 rate | concurrency semaphore, backoff |
| AR-15 | Frontend/API contract drift | Medium | Medium | type errors, 422s | generated client types, parity check |

## Risk review cadence

- Before each milestone exit: reassess AR-01, AR-02, AR-04.
- After any provider incident: add/amend a row.
- Quarterly: full pass with the security reviewer.

## Escalation

Any risk reaching "Critical impact + High likelihood" halts feature work until mitigated or accepted in writing by the architecture owner (recorded as an ADR amendment).

## Dependencies

[architecture-decisions](architecture-decisions.md).

## Acceptance criteria

- Each risk names an indicator that can be observed in a dashboard or test.
- Mitigations that are implemented link to the relevant document section.

## Related documents

- [risk-register](../15-implementation/risk-register.md)
- [architecture-decisions](architecture-decisions.md)
- [open-questions](../15-implementation/open-questions.md)
