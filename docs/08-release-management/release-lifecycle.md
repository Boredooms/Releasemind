# Release Lifecycle

## Purpose

Describe the release domain end to end: states, artifacts, actors and the invariants that hold across them.

## Scope

Domain overview. Transition table in [release-state-machine](release-state-machine.md).

## Artifacts

| Artifact | Purpose |
| --- | --- |
| `releases` | the aggregate: identity, status, exposure, policy snapshot |
| `rollout_stages` | the ladder |
| `release_flags` | Flagsmith mapping |
| `release_changes` | code context |
| `release_policies` + snapshot | thresholds and approval rules |
| `approvals` | authorisations |
| `release_decisions` | guardrail outcomes per window |
| `release_operations` | provider writes and verifications |
| `incidents`, `autopsy_reports` | outcome records |

## Lifecycle

```mermaid
flowchart LR
  A[draft] --> B[analyzing]
  B --> C[ready]
  C --> D[running]
  D --> E[awaiting_approval]
  E --> D
  D --> F[paused]
  F --> D
  F --> G[rolling_back]
  G --> H[rolled_back]
  D --> I[completed]
  D --> J[failed]
  C --> K[cancelled]
  B --> K
```

## Stage lifecycle

```mermaid
stateDiagram-v2
    [*] --> pending
    pending --> proposed: window complete + PASS
    proposed --> awaiting_approval: approval required
    proposed --> authorized: no approval required
    awaiting_approval --> authorized: approved
    awaiting_approval --> pending: rejected/expired
    authorized --> applying
    applying --> active: verified
    applying --> failed: write/verify failure
    active --> paused: BLOCK/drift/operator
    paused --> active: resume
    active --> rolled_back: rollback
```

## Actors

| Actor | May do |
| --- | --- |
| release_manager | create, start, advance (with approval), pause, resume, propose rollback |
| approver | approve/reject, pause, kill switch |
| admin/owner | all, plus policy edits |
| system (orchestrator) | propose, apply, verify, pause on BLOCK/drift, complete |
| telemetry-engine | emit window events only |

## Invariants

1. One active stage per release.
2. Exposure equals the active stage's percentage after verification.
3. Every transition has audit + outbox rows in the same transaction.
4. No transition to `active` without verification.
5. Approval binds to a stage and a percentage; it cannot be reused.
6. Policy snapshot immutable once started.
7. `completed` requires the terminal stage active and verified.
8. `rolled_back` requires a verified rollback operation.

## Timeline of a healthy release (demo)

| Time | Event | State |
| --- | --- | --- |
| T+0 | created | draft |
| T+1 m | analysis complete (risk high) | ready |
| T+2 m | start approved (auto for stage 1) | running @ 1 % |
| T+3 m | segment 1 % verified | stage 1 active |
| T+8 m | window closes, PASS | stage 2 proposed |
| T+8 m | approval requested | awaiting_approval |
| T+40 m | approved | stage 2 authorized |
| T+41 m | 10 % verified, 10 probes | running @ 10 % |

## Failure timeline (demo)

| Time | Event | State |
| --- | --- | --- |
| T+50 m | regression window closes (2.4 % failure, P95 620 ms) | — |
| T+50 m | decision BLOCK | stage paused |
| T+50 m | release paused, approvers notified | paused |
| T+58 m | rollback requested | paused |
| T+70 m | rollback approved, applied, verified | rolled_back |

## What a release is not

- Not a deployment: ReleaseMind does not deploy code.
- Not a flag: it references a Flagsmith feature.
- Not reversible in all cases: a flag cannot undo a migration or a payment (see [rollback-policy](rollback-policy.md)).

## Dependencies

[release-state-machine](release-state-machine.md).

## Acceptance criteria

- Every invariant has an automated test.
- The timelines above are reproducible by the E2E suite.
- No path to `completed` bypasses verification.

## Related documents

- [progressive-delivery](progressive-delivery.md)
- [guardrail-engine](guardrail-engine.md)
