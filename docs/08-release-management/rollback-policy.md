# Rollback Policy

## Purpose

Define what rollback means, when it is required, how it is authorised and what it cannot fix.

## Scope

Rollback semantics. Transition details in [release-state-machine](release-state-machine.md).

## What rollback is

Rollback reduces or removes exposure by changing the provider configuration. It does **not** revert code, database migrations, or executed side effects.

| Rollback mode | Provider change | Effect |
| --- | --- | --- |
| `previous_percentage` (default) | segment split ← previous stage % | new identities stop receiving the feature; existing may keep it depending on assignment |
| `disable_feature` | segment override `enabled = false` | all identities in the segment stop receiving it |

Neither changes the environment default.

## When rollback is warranted

| Trigger | Recommended action |
| --- | --- |
| Guardrail `BLOCK` with user-facing impact | rollback (or pause first, then decide) |
| Incident reported externally | rollback |
| Data corruption suspected | disable immediately (kill switch), then rollback |
| Uncertainty / noisy metrics | pause and investigate; rollback only if evidence confirms harm |

Default policy: **pause on BLOCK, do not auto-rollback** (`auto_rollback_on_block = false`). Auto-rollback is available for teams that want it and is recorded as an explicit choice.

## Approval

| Policy | Behaviour |
| --- | --- |
| `rollback_requires_approval = true` (default) | rollback creates an approval of kind `rollback`; execution waits |
| `false` | the requester's action executes immediately (still audited) |

Rollback approval has the same TTL and eligibility rules as stage approval ([approval-workflow](approval-workflow.md)).

## Limits and honest caveats

1. **Irreversible effects persist.** Payments captured, emails sent, records written, migrations applied — the flag only gates future behaviour.
2. **Assignment stickiness.** Depending on the provider's split implementation, identities previously inside the canary may remain on the new path. Verification uses bands, and the UI states the exposure figure, not "all users reverted".
3. **Cached clients.** Applications caching flag documents may take their cache TTL to see the change.
4. **Multiple features.** A release with several features rolls back each mapping; if they were rolled out at different stages, the rollback target is the previous stage's percentage for all of them.
5. **Downstream state.** Feature-disabled code paths sometimes leave partial state (e.g. a half-migrated record). Documented per project as a release note field.

## Rollback execution

```mermaid
sequenceDiagram
  participant U as Operator
  participant CP as Control Plane
  participant DB as PostgreSQL
  participant O as Orchestrator
  participant FS as Flagsmith
  U->>CP: POST rollback {mode, reason}
  alt approval required
    CP->>DB: create rollback approval
    CP-->>U: 202 {approval_id}
    U->>CP: approve (approver)
  end
  CP->>DB: release=rolling_back, outbox rollback.requested
  O->>FS: write target state
  O->>FS: read back + probes
  O->>DB: rolled_back + audit + incident link
```

## Failure of rollback

If the write or verification fails after retries:

- release → `failed` (not `rolled_back`),
- incident created with `trigger = verification_failure`,
- alert to admins,
- runbook: [failure runbooks](../14-operations/failure-runbooks.md#rollback-failure).

A `failed` release is terminal until an operator manually corrects provider state and records a resolution; there is no silent recovery.

## Post-rollback

| Step | Action |
| --- | --- |
| Incident | linked incident set to `mitigated` (not auto-resolved) |
| Autopsy | available; summary includes the failing check and rollback duration |
| Audit | `release.rollback_started`, `flagsmith.override.updated`, `flagsmith.state.verified`, `release.rolled_back` |
| Memory | the release is indexed as a failure outcome for future risk scoring |

## Testing

| Scenario | Expectation |
| --- | --- |
| Rollback with approval required | no provider write before approval |
| Rollback with approval disabled | executes immediately, audited |
| Rollback verification mismatch | release `failed`, incident created |
| Rollback at 1 % (first stage) | "previous percentage" = disable (no previous stage) — policy must handle |
| Double rollback request | second is `NoOp` |

Edge case: at stage 1 there is no previous percentage. The engine maps `previous_percentage` at stage 1 to `disable_feature` and records the substitution. As implemented, the substitution writes a 0 % split with read-back instead of disabling the override; see [ADR-026](../adr/adr-026-stage-one-rollback-split.md).

## Dependencies

[rollout-policy](rollout-policy.md).

## Acceptance criteria

- Rollback never claims to revert code or data.
- Approval rules enforced (test).
- Failed rollback is loud, not silent.

## Related documents

- [kill-switch-workflow](kill-switch-workflow.md)
- [ADR-018](../adr/adr-018-approval-and-rollback-policies.md)
