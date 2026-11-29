# ADR-018: Stage-gated approvals and verification-bound rollback

## Status

Accepted — 2026-11-28.

## Context

Progressive delivery needs human control at risky exposure levels and a fast way back. Two naive designs are dangerous: approvals that never expire (a stale approval authorises a much later change) and rollbacks that write the "previous" percentage from configuration (which may no longer match reality).

## Decision

**Approvals:** required at configurable stage percentages (default 1 % → 5 % free, 10 %, 25 %, 50 %, 100 % gated). Each approval is bound to `(release_id, stage_id, target_percentage)` with a TTL (default 24 h), single-use, and cannot be self-approved by default. Expired or superseded approvals are unusable.

**Rollback:** only to a **previously verified** stage's percentage, recorded from the verification result rather than recomputed from config. Rollback is itself an operation with verification; if verification fails, the release enters `paused`, never a claimed `rolled_back`.

## Rationale

- Approvals authorise a specific state, not "the release" generally.
- Rollback targets observed history, which is the only trustworthy source.
- Consistent with verification-before-applied.

## Consequences

| Positive | Negative |
| --- | --- |
| No stale authorisation | more approval friction |
| Rollback cannot invent a state | requires storing verified percentages per stage |
| Errors are visible (paused) | humans must intervene on rollback failure |

## Related

- [approval-workflow](../08-release-management/approval-workflow.md)
- [rollback-policy](../08-release-management/rollback-policy.md)
- [failure-runbooks](../14-operations/failure-runbooks.md#rollback-failure)
