# ADR-016: Explicit release state machine with verified transitions

## Status

Accepted — 2026-11-28.

## Context

A release moves through draft → analyzing → ready → running (stages: applying → verifying → observing) → completed, with side branches for paused, rolling back, rolled back, killed and failed. Ad-hoc status updates would permit impossible states (advanced without verification, two active stages, resumed after kill).

## Decision

Model the release lifecycle as an explicit state machine with a transition table (T1–T13): each transition declares allowed source states, preconditions, required permission, side effects (audit event, outbox event) and guards (fresh `pass` decision, `verified_at` present). Illegal transitions return `release.invalid_transition` (409). Stage state is encoded by two timestamps plus a `stage_status`, constrained so "applied but unverified" is representable and "verified without verification" is not (`CHECK verified_at IS NULL OR verified = true`).

## Rationale

- Impossible states become unrepresentable or rejected.
- Audit and side effects are attached to transitions, not scattered in handlers.
- Testable exhaustively (17 statuses × transitions).

## Consequences

| Positive | Negative |
| --- | --- |
| Safety invariants enforced centrally | more upfront design than status strings |
| Full test coverage of transitions | new flows require a table change + tests |
| Predictable error codes | — |

Rejected: free-form status updates, event-sourcing-only (added complexity without need at this scale).

## Related

- [release-state-machine](../08-release-management/release-state-machine.md)
- [ADR-018](adr-018-approval-and-rollback-policies.md)
