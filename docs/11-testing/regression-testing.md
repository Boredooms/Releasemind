# Regression Testing

## Purpose

Ensure fixed bugs stay fixed and behaviour changes are intentional.

## Scope

Policy and mechanics.

## Rules

1. Every bug fix includes a failing test that reproduces the bug, committed with the fix.
2. Every production incident produces at least one new test or a documented reason why a test is impossible.
3. Any change to the canonical numbers (thresholds, demo metrics) requires updating docs and tests together.
4. Deprecated behaviour removals happen with the test deletion in the same change.

## Bug test format

Name the test after the bug: `advance_rejects_stale_provider_split_when_verification_mismatch`. Include the issue id in a comment when one exists.

## Change classification

| Change | Extra verification |
| --- | --- |
| Internal refactor | full suite; no behaviour test changes |
| Rule change (e.g. comparator) | update unit fixtures + docs + a note in the changelog |
| Schema change | migration test + contract regeneration |
| UI change | component tests + a11y check |

## Flaky-test quarantine

Quarantined tests are listed in the PR description with owner and deadline (≤ 14 days). Quarantine means "not blocking merge", not "deleted".

## Baseline snapshots

Schema snapshot and OpenAPI snapshot are committed; unexpected diffs must be reviewed, not auto-accepted.

## Historical regression suite

Scenarios S1–S20 and RS-01…RS-12 form the permanent safety net; they may be extended but not removed without an ADR.

## Acceptance criteria

- Fixes include tests (review checklist).
- Snapshots reviewed deliberately.
- No silent test deletion.

## Related documents

- [testing-strategy](testing-strategy.md)
- [acceptance-testing](acceptance-testing.md)
