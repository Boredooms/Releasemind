# Rollout Safety Testing

## Purpose

Prove the safety properties that make progressive delivery trustworthy.

## Scope

Invariant tests across the rollout lifecycle.

## Invariants

| ID | Invariant | Test |
| --- | --- | --- |
| RS-01 | No advance without verified provider state | mock returns stale split → no advance |
| RS-02 | No advance without a `pass` decision | force block → 409 |
| RS-03 | No advance past 100 % | advance at 100 % → 409 |
| RS-04 | Rollback only to a previously verified stage | rollback from 1 % → 409 |
| RS-05 | Kill switch requires reason and permission | both tested |
| RS-06 | Exactly one active stage | concurrent advance test |
| RS-07 | Percentage monotonic except on rollback/kill | sequence test |
| RS-08 | Thresholds cannot loosen after start | PATCH rejected |
| RS-09 | Self-approval blocked by default | tested |
| RS-10 | Synthetic evidence never advances production | tested |
| RS-11 | Drift pauses before next window | tested |
| RS-12 | Outcome transitions are terminal | advance after completed → 409 |

## Sequence test (RS-07)

1 → 5 → 10 → 25 → 50 → 100, asserting at each step: applied percentage, verified flag, audit row, decision linked. Then rollback 100 → 50 and assert the audit and provider state.

## Concurrency test

20 parallel `advance` calls: exactly one provider write, 19 `NoOp`/409 responses depending on timing, one stage transition.

## Recovery test

Kill the orchestrator between provider write and verification; on restart the operation is reconciled and either verified or marked failed — never left "applied" without verification.

## Manual companion

A documented manual run of the demo journey (S20) with a human checking that each UI state matches the backend state. Recorded per milestone.

## Acceptance criteria

- RS-01…RS-12 automated.
- Concurrency and recovery tests deterministic over 10 runs.
- Manual run recorded before each milestone sign-off.

## Related documents

- [release-state-machine](../08-release-management/release-state-machine.md)
- [release-recovery](../08-release-management/release-recovery.md)
