# ADR-026: Stage-1 rollback writes a 0 % split instead of disabling the override
## Status
Accepted — 2026-11-29.
## Context
[rollback-policy](../08-release-management/rollback-policy.md) maps `previous_percentage` at stage 1 (no previous verified stage) to `disable_feature`, which sets the segment override to `enabled = false`. The Flagsmith adapter verifies only segment percentage splits (`set_segment_percentage` with read-back). On v2-versioned environments an override change requires creating a version, editing feature states and publishing, which the adapter does not yet do or verify.
## Decision
1. A rollback writes the percentage of the highest earlier stage with status `completed` (the previously verified stage), then reads it back.
2. At stage 1 there is no such stage. The rollback writes a 0 % split through the same verified path. With a 0 % split the segment matches no identity, so no identity receives the override.
3. The substitution is recorded on the `release_operations` row (`desired_state.substituted_for_disable_feature = true`) and in the audit entry.
4. A failed write or read-back moves the release to `failed`, opens a `verification_failure` incident with `trigger_check = rollback`, and leaves `current_percentage` at the last verified value (T11).
## Rationale
- Every provider write stays behind a verified read-back; an unverified override toggle would break that invariant.
- A 0 % split has the same exposure effect for the segment as a disabled override.
## Consequences
| Positive | Negative |
| --- | --- |
| One verified write path for apply and rollback | Identities matched by other means than the split are not covered; the override stays enabled |
| No dependency on v2 versioning publish flow | `disable_feature` as an explicit operator mode is still not available |
Rejected: disabling the override without read-back (violates the verify-before-record invariant), refusing rollback at stage 1 (leaves exposure in place during an incident).
## Related
- [rollback-policy](../08-release-management/rollback-policy.md)
- [release-state-machine](../08-release-management/release-state-machine.md)
- [ADR-022](adr-022-flagsmith-connection-flow.md)