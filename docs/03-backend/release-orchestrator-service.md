# Release Orchestrator Service

## Purpose

Specify the enforcement core: the only component permitted to change production exposure. Define its command loop, decision points, provider interaction, verification and persistence.

## Scope

`services/release-orchestrator`. Domain semantics in [release-state-machine](../08-release-management/release-state-machine.md) and [guardrail-engine](../08-release-management/guardrail-engine.md).

## Responsibility

1. Consume internal events (`release.command.issued`, `approval.decided`, `telemetry.window.completed`, `drift.detected`).
2. Validate the transition against the state machine and policy.
3. Compute desired provider state.
4. Perform the provider write with idempotency and reconciliation.
5. Verify by read-back and identity probes.
6. Persist the outcome, audit, and the next event — atomically.

It does not serve UI routes, create releases, or decide what thresholds are (policy comes from the DB).

## Main loop

```mermaid
flowchart TD
  A[Claim outbox batch] --> B[For each event]
  B --> C{advisory lock on release}
  C -->|busy| R[requeue 5s]
  C -->|acquired| D[Load release + stage + policy + approval]
  D --> E{Command still applicable?}
  E -->|no| N[Record no_op / superseded]
  E -->|yes| F[Validate transition]
  F -->|invalid| X[Record rejected + audit]
  F -->|valid| G[Compute DesiredState]
  G --> H{Approval required and valid?}
  H -->|no| P[Pause and record approval_missing]
  H -->|yes| I[Provider write]
  I --> J{Timeout?}
  J -->|yes| K[Reconcile GET]
  J -->|no| V[Verify read-back + probes]
  K --> V
  V -->|match| S[Stage active, audit, outbox]
  V -->|mismatch| T[Retry <=3 then verification_failed, pause]
```

## Command set

| Command | Precondition | Provider write | Result |
| --- | --- | --- | --- |
| `StartRelease` | release `ready`, stage 1 proposed or auto-authorised | set stage 1 percentage | stage `active` |
| `AdvanceStage` | current `active`, decision `PASS`, approval if required | set next percentage | previous `skipped`, next `active` |
| `PauseRelease` | release `running`/`awaiting_approval` | none | stage/release `paused` |
| `ResumeRelease` | release `paused` | none | resume at current percentage |
| `RollbackRelease` | approval granted per policy | previous percentage or disable | `rolled_back` |
| `KillSwitch` | permission + reason | disable segment override (or env state) | `paused`, `kill_switch=true` |
| `EvaluateGuardrails` | window `completed` | none | decision row |

## Desired state computation

```text
DesiredState {
  environment_id, feature_key, segment_id,
  segment_percentage: stage.percentage,
  feature_enabled_for_segment: true,
  preserve_conditions: true,
  preserve_identity_overrides: true
}
```

Rules:

1. Only the segment percentage changes during progressive stages.
2. The environment-level default MUST remain disabled unless the stage is terminal 100 % *and* policy says `promote_to_environment_default = true` (default false — keeping exposure in the segment keeps rollback trivial).
3. Existing segment conditions are preserved; only the percentage-split rule is replaced.
4. Identity overrides are never touched.

## Provider interaction

| Step | Call | Timeout | Retry |
| --- | --- | --- | --- |
| Pre-read | read segment | 10 s | 1 |
| Write | update segment percentage | 10 s | 3 with jitter, only if idempotent |
| Post-read | read segment | 10 s | 2 |
| Probes | evaluate 10 identities | 10 s | 1 |

On write timeout: **do not retry immediately**; perform post-read. If post-read shows desired state, treat as applied. Otherwise retry once per attempt, up to 3 attempts total.

## Verification

Passes when all are true:

- `segment.percentage == desired.segment_percentage`
- `segment.feature_override.enabled == desired.feature_enabled_for_segment`
- `segment.id == desired.segment_id`
- At least 8 of 10 probes return the expected boolean, and **no probe outside the split** evaluates true.
- Environment default unchanged (unless promotion policy).

Verification record stores: desired, observed (redacted), probe results, duration, provider request ids.

## Persistence per command

One transaction:

1. `release_operations` row: `operation_key`, `attempt`, `request_hash`, `provider_request_id`, `status`, `verified_at`, `error`.
2. `rollout_stages` status transition.
3. `releases` status transition (guarded `WHERE status = $expected`).
4. `release_decisions` row when evaluating guardrails (with `inputs_hash`).
5. `audit_logs` row.
6. Next `outbox_events` row.

## Concurrency

- `pg_try_advisory_xact_lock(hashtext('release:' || release_id))` per command.
- Semaphore of 8 concurrent provider calls across the process.
- Idempotency: `release_operations.operation_key` unique; a duplicate command returns the stored outcome (`NoOp`).

## Failure handling matrix

| Situation | Status written | Next |
| --- | --- | --- |
| Approval missing/expired | `awaiting_approval` or `paused` | record + notify |
| Decision `BLOCK` | stage `paused` | incident candidate |
| Decision `UNKNOWN` | stage `active` (no advance) | extend window |
| Provider 401/403 | stage `failed`, integration `invalid_credentials` | alert admin |
| Provider 429 | none (requeue) | retry after `Retry-After` |
| Verification mismatch ×3 | stage `failed`, release `paused` | incident + alert |
| DB write fails after successful provider write | operation `orphaned` | reconcile job fixes state |

The last case is the most dangerous: the provider changed but the DB did not record it. Recovery worker reconciles provider state against `release_operations` before any retry, then repairs the DB row.

## Observability

- Span `orchestrator.command` with attributes `release.id`, `stage.percentage`, `decision`, `verification.result`.
- Metrics: `orchestrator_commands_total{result}`, `provider_calls_total{provider,status}`, `verification_failures_total`, `command_duration_seconds`.

## Dependencies

[flagsmith-integration](../07-integrations/flagsmith-integration.md), [transactional-outbox](../02-architecture/transactional-outbox.md).

## Acceptance criteria

- Nothing but this service issues a provider write (code review rule + test).
- Duplicate command produces one provider effect.
- Timeout path reconciles before retrying (test with wiremock 504 then 200).
- Every command writes audit and outbox in the same transaction.

## Related documents

- [rollout-policy](../08-release-management/rollout-policy.md)
- [release-recovery](../08-release-management/release-recovery.md)
- [concurrency-model](concurrency-model.md)
