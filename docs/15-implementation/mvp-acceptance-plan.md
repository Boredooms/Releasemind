# MVP Acceptance Plan

## Purpose

Define what "MVP is done" means in checkable terms.

## Scope

MVP scope from [mvp-definition](../01-product/mvp-definition.md).

## Must be true

| # | Statement | Check |
| --- | --- | --- |
| 1 | A user signs in and belongs to an organisation | E1 |
| 2 | A project can be connected to Flagsmith and GitHub | E2, E4 |
| 3 | A release can be created with a policy snapshot | S1 |
| 4 | Starting a release applies 1 % and verifies it | S3, RS-01 |
| 5 | A healthy window produces `pass` | S8 |
| 6 | A regression window produces `block` and pauses | S9, S12 |
| 7 | Approvals are required, expire and cannot self-approve | S5–S7 |
| 8 | Rollback returns to the previous verified stage | S13 |
| 9 | Kill switch disables the feature with a reason | S14 |
| 10 | Drift pauses a release | S15 |
| 11 | Insufficient data yields `unknown`, never `pass` | S10 |
| 12 | Autopsy shows timeline + evidence | E15 |
| 13 | Cross-tenant access is impossible | S17 |
| 14 | The demo journey is reproducible from scratch | acceptance-testing steps 1–10 |

## Explicitly out of MVP

Statistical experiment significance, AI analysis, custom guardrails, multi-region, SSO, on-call 24/7, public API SDKs beyond telemetry, mobile.

## Evidence pack

For each row: the test name or recorded manual step, plus a screenshot or API capture for the UI-facing ones.

## Failure rule

If any row is false, the MVP is not done. There is no partial MVP with a broken safety invariant (rows 4, 5, 6, 11, 13 are non-negotiable).

## Sign-off

| Role | Confirms |
| --- | --- |
| Product | rows 1–3, 12, 14 |
| Engineering | rows 4–11, 13 |
| Security | row 13 + threat model review |

## Acceptance criteria

- All 14 rows evidenced.
- Out-of-scope list agreed.
- Sign-off recorded.

## Related documents

- [acceptance-testing](../11-testing/acceptance-testing.md)
- [mvp-definition](../01-product/mvp-definition.md)
