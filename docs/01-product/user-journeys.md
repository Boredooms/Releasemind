# User Journeys

## Purpose

Describe end-to-end journeys with steps, systems touched, states and failure branches, so screens and APIs can be validated against them.

## Scope

Journeys J1–J6. Screen-level layout is in [04-frontend/screens](../04-frontend/screens/command-center.md).

## Journey 1 — First-run onboarding

```mermaid
journey
  title New admin onboarding
  section Sign in
    Sign in with GitHub: 5: Admin
    Accept org creation: 4: Admin
  section Configure
    Create project: 4: Admin
    Connect Flagsmith: 3: Admin
    Connect GitHub: 3: Admin
  section First release
    Create release: 4: Admin
    Analyze: 4: Admin
    Start at 1%: 5: Admin
```

Steps: `/login` → Clerk session → `/app` → organisation creation → project wizard (3 steps) → integration checklist → release wizard.

Failure branches: Clerk unavailable → inline retry; Flagsmith token invalid → `invalid_credentials` with remediation text; GitHub app not installed → deep link to installation URL.

## Journey 2 — Healthy rollout to 10 %

| # | Actor | Action | State after |
| --- | --- | --- | --- |
| 1 | Release manager | Open release → Start | `running`, stage 1 `applying` |
| 2 | Orchestrator | Write segment 1 %, verify | stage 1 `active` |
| 3 | Telemetry | Synthetic generator sends 1,000 events | window open |
| 4 | Orchestrator | Window closes, evaluate | decision `PASS` |
| 5 | Orchestrator | Propose stage 2 (10 %) | stage 2 `awaiting_approval`, release `awaiting_approval` |
| 6 | Approver | Approve with reason | stage 2 `authorized` |
| 7 | Orchestrator | Write 10 %, verify, probe identities | stage 2 `active`, release `running` |
| 8 | UI | Show `10% verified` with evidence | — |

## Journey 3 — Regression and pause

1. Window at 10 % closes with failure 2.4 %, P95 620 ms.
2. Guardrail `payment_failure_rate` and `p95_latency` fail → decision `BLOCK`.
3. Orchestrator pauses stage and release; no provider write.
4. Approvers receive email; Decision Center shows failing checks with actual vs threshold.
5. Release manager requests rollback → approval required by policy.

## Journey 4 — Approval-controlled rollback

1. Rollback request created (`rollback_approval`).
2. Approver reviews impact and approves.
3. Orchestrator writes previous percentage (or disable per policy), verifies.
4. Release `rolled_back`, incident linked, autopsy draft created.

## Journey 5 — Drift discovered

1. Scheduler reconciles active release every 15 min.
2. Observed 100 % vs desired 10 % with no matching audit action.
3. `drift.detected` emitted; release paused; banner on release and Flagsmith pages.
4. Admin resolves in Flagsmith UI; reconciliation records `resolved` with actor.

## Journey 6 — Insufficient data

1. Stage active but only 12 attributed events arrive.
2. Sample sufficiency fails → decision `UNKNOWN`.
3. UI shows "Insufficient evidence" and the minimum required; advancement blocked, no approval offered.
4. Operator may extend the window; extension is audited.

## Journey state summary

```mermaid
stateDiagram-v2
    [*] --> Draft
    Draft --> Analyzing
    Analyzing --> Ready
    Ready --> Running
    Running --> AwaitingApproval
    AwaitingApproval --> Running: approved + verified
    AwaitingApproval --> Running: rejected (stays at stage)
    Running --> Paused: BLOCK / drift / manual
    Paused --> Running: resume
    Paused --> RollingBack: rollback approved
    RollingBack --> RolledBack
    Running --> Completed: 100% verified
```

## Dependencies

[jobs-to-be-done](jobs-to-be-done.md), [release-state-machine](../08-release-management/release-state-machine.md).

## Acceptance criteria

- Each journey has an E2E test in [end-to-end-testing](../11-testing/end-to-end-testing.md).
- Every failure branch has a documented error code and UI state.

## Related documents

- [use-cases](use-cases.md)
- [approval-workflow](../08-release-management/approval-workflow.md)
