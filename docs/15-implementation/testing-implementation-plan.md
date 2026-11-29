# Testing Implementation Plan

## Purpose

Build the test suite alongside the code, not after it.

## Scope

Test creation order.

## Order

| Step | Suite | When |
| --- | --- | --- |
| 1 | Rust unit harness + builders + test clock | M0 |
| 2 | `sqlx::test` harness + migration test | M1 |
| 3 | Auth/token tests + tenant matrix | M1 |
| 4 | State machine transition tests (T1–T13) | M2 |
| 5 | Outbox relay tests (claim/retry/restart) | M2 |
| 6 | Provider mock + fault modes | M3 |
| 7 | Verification/drift tests | M3 |
| 8 | Telemetry fixtures + metric reference tests | M4 |
| 9 | Window close and late-data tests | M4 |
| 10 | API matrix harness (roles × routes) | M2+ |
| 11 | Frontend RTL setup + MSW | M5 |
| 12 | Playwright stack + 18 journeys | M5 |
| 13 | Contract drift check | M4 |
| 14 | Load/chaos/security suites | M6 |

## Rules

- A test harness is built **before** the feature it tests in each step.
- Fixtures are generated, not hand-written.
- No test depends on execution order or wall-clock time.
- Every bug fix adds a regression test in the same PR.

## Minimum per milestone

M2: transition + outbox. M3: provider + verification. M4: metrics + guardrails. M5: E2E core. M6: resilience + security.

## Traps

| Trap | Consequence |
| --- | --- |
| Deferring E2E to the end | integration surprises |
| Mocking the database in integration tests | false confidence |
| Snapshotting screens | brittle, meaningless diffs |
| Testing after UI freeze | rework |

## Acceptance criteria

- Harnesses exist before features.
- All 20 required scenarios implemented by M6.
- No suite over its runtime budget.

## Related documents

- [testing-strategy](../11-testing/testing-strategy.md)
- [test-data-management](../11-testing/test-data-management.md)
