# Release State Machine

## Purpose

Specify every valid transition with preconditions, permissions, transaction content, external operations, verification, failure handling and audit event.

## Scope

Release and stage transitions. Domain overview in [release-lifecycle](release-lifecycle.md).

## Diagram

```mermaid
stateDiagram-v2
    [*] --> draft
    draft --> analyzing: analyze
    analyzing --> ready: analysis_complete
    analyzing --> ready: analysis_degraded
    ready --> running: start
    ready --> cancelled: cancel
    running --> awaiting_approval: stage_eligible_and_approval_required
    awaiting_approval --> running: approval_granted_and_verified
    awaiting_approval --> running: approval_rejected
    running --> paused: guardrail_block
    running --> paused: drift_detected
    running --> paused: operator_pause
    awaiting_approval --> paused: operator_pause
    paused --> running: resume
    paused --> rolling_back: rollback_authorized
    running --> rolling_back: rollback_authorized
    rolling_back --> rolled_back: rollback_verified
    rolling_back --> failed: rollback_failed
    running --> completed: terminal_stage_verified
    running --> failed: stage_failed
    awaiting_approval --> failed: approval_no_approver_timeout
```

## Release transitions

### T1 draft → analyzing

- **Command:** `POST /releases/{id}/analyze`. **Permission:** `release:create`.
- **Preconditions:** status `draft`; GitHub integration connected (soft); at least one change or manual flag.
- **Transaction:** status, `updated_at`, audit, outbox `release.analysis.requested`.
- **External:** none (the orchestrator/ingress fetches later).
- **Verification:** n/a.
- **Failure:** GitHub unavailable → `analysis_degraded` path (still `ready`).
- **Audit:** `release.analyzed`.

### T2 analyzing → ready

- **Trigger:** orchestrator completes risk scoring (or degrades).
- **Preconditions:** status `analyzing`.
- **Transaction:** `risk_level`, `risk_score`, `risk_signals`, `risk_rules_version`, status, audit, outbox.
- **Audit:** `release.analysis.completed`.

### T3 ready → running (start)

- **Command:** `POST /start`. **Permission:** `release:start`.
- **Preconditions:** `ready`; environment mapped; feature exists; integration healthy; no open drift.
- **Transaction:** status `running`, stage 1 `authorized`, `current_stage_id`, `current_percentage = 0` (until verified), `started_at`, audit, outbox `rollout.stage.authorized`.
- **External:** provider write for stage 1 (async, orchestrator).
- **Verification:** on completion stage 1 → `active`, `current_percentage = 1`.
- **Failure:** provider error → stage `failed`, release `paused`.
- **Audit:** `release.started`, then `flagsmith.override.updated`, `flagsmith.state.verified`.

### T4 running → awaiting_approval

- **Trigger:** window complete, decision `PASS`, next stage requires approval.
- **Transaction:** stage `proposed` → `awaiting_approval`, release `awaiting_approval`, create approval, audit, outbox `approval.requested`.
- **External:** email queued.
- **Permission:** system.

### T5 awaiting_approval → running (approved)

- **Command:** approve. **Permission:** `approval:decide`.
- **Preconditions:** approval pending, unexpired, actor permitted, self-approval policy, evidence still valid (decision younger than 2 windows).
- **Transaction:** approval `approved`, stage `authorized`, release `running`, `target_percentage` = next stage, audit, outbox `approval.decided` + `rollout.stage.authorized`.
- **External:** provider write (async).
- **Failure:** write/verify failure → stage `failed`, release `paused`.

### T6 awaiting_approval → running (rejected)

- **Command:** reject. **Permission:** `approval:decide`.
- **Transaction:** approval `rejected`, stage `pending`, release `running` at current percentage, audit.
- **Effect:** no provider write; the ladder stays where it is.

### T7 running → paused

Three triggers: guardrail `BLOCK`, drift, operator.

| Trigger | Actor | Transaction | Provider effect |
| --- | --- | --- | --- |
| BLOCK | system | stage `paused`, release `paused`, decision reference, incident candidate, audit, outbox `rollout.paused` | none — exposure unchanged |
| Drift | system | same + drift ref | none |
| Operator | user with `release:pause` | same with reason | none |

Critical rule: **pausing never changes exposure**. Reducing exposure is a rollback, which has its own approval path.

### T8 paused → running (resume)

- **Permission:** `release:resume`. **Preconditions:** drift resolved (if any), approval not required for resume.
- **Transaction:** stage `active`, release `running`, window restarted (`window_started_at = now()`), audit.
- **Effect:** monitoring resumes at the same exposure.

### T9 running/paused → rolling_back

- **Command:** `POST /rollback`. **Permission:** `release:rollback`.
- **Preconditions:** status `running`|`paused`|`awaiting_approval`; rollback approval if policy requires; mode valid.
- **Transaction:** release `rolling_back`, stage `authorized` for rollback operation, audit, outbox `release.rollback.requested`.
- **External:** provider write (previous percentage or override disabled).
- **Verification:** read-back + probes.
- **Audit:** `release.rollback_started`.

### T10 rolling_back → rolled_back

- **Trigger:** rollback verified. **Transaction:** release `rolled_back`, stage `rolled_back`, `completed_at`, audit, outbox `release.rolled_back`.
- **Incident:** linked incident marked mitigated (not auto-resolved).

### T11 rolling_back → failed

- **Trigger:** rollback write or verification failed after retries.
- **Transaction:** release `failed`, incident created with `trigger=verification_failure`, alert.
- **Note:** `failed` from rollback is the worst state; it requires manual provider intervention and is documented in the runbook.

### T12 running → completed

- **Preconditions:** terminal stage (100 %) `active` and verified.
- **Transaction:** release `completed`, `completed_at`, stage `active`, audit, outbox `release.completed`.

### T13 → cancelled

- **Preconditions:** `draft` or `ready`. **Permission:** `release:create` (creator) or admin.
- **Effect:** no provider interaction.

## Stage transitions (summary)

| From | To | Guard | Audit |
| --- | --- | --- | --- |
| pending | proposed | window complete + PASS | `stage.proposed` |
| proposed | awaiting_approval | policy requires approval | `approval.requested` |
| proposed | authorized | approval not required | `stage.authorized` |
| awaiting_approval | authorized | approval valid | `approval.approved` |
| authorized | applying | orchestrator claimed | `stage.applying` |
| applying | active | verification match | `flagsmith.state.verified` |
| applying | failed | retries exhausted | `verification.failed` |
| active | paused | BLOCK/drift/operator | `stage.paused` |
| paused | active | resume | `stage.resumed` |
| active | rolled_back | rollback verified | `stage.rolled_back` |

## Illegal transitions (tests)

| Attempt | Result |
| --- | --- |
| advance while `paused` | `409 release.invalid_transition` |
| start while `draft` | 409 |
| approve after expiry | 409 `approval.expired` |
| complete without 100 % verified | 409 |
| rollback while `completed` | 409 |
| two starts | second is `NoOp` |

## Implementation notes

- Table-driven: `fn transition(from: Status, cmd: Command) -> Result<Status, TransitionError>`.
- Property test: random command sequences never produce an invalid state or two active stages.
- Every transition writes audit + outbox in one transaction; the function returns the events to emit.

## Dependencies

[release-lifecycle](release-lifecycle.md), [ADR-016](../adr/adr-016-release-state-machine.md).

## Acceptance criteria

- Table here equals the code table (single source reviewed together).
- Property tests pass with 10 000 random sequences.
- No transition bypasses audit/outbox.

## Related documents

- [approval-workflow](approval-workflow.md)
- [rollback-policy](rollback-policy.md)
- [release-recovery](release-recovery.md)
