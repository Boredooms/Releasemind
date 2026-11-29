# Release Operations

## Purpose

Define how operators support customers' releases without taking over their decisions.

## Scope

Operational support for the product's core workflow.

## Support posture

ReleaseMind provides evidence and guardrails; the customer's team decides. Support may:

- Explain why a release is paused.
- Verify provider state read-only.
- Requeue a failed operation.
- Restore an accidentally deleted integration (if audited and authorised).

Support may **not**:

- Approve a stage on the customer's behalf.
- Override a guardrail block.
- Disable verification.

## Common customer issues

| Report | Diagnosis | Resolution |
| --- | --- | --- |
| "Release stuck in verifying" | provider unreachable or split mismatch | check drift panel; if drift, customer decides |
| "Decisions are unknown" | insufficient samples or missing business metric | extend window or configure metric mapping |
| "Approval email missing" | Resend delivery or wrong recipient | check delivery log; resend |
| "We can't advance" | approval pending or block decision | explain the state, not just the error |
| "Flag changed outside ReleaseMind" | drift | explain the pause and the options |
| "Rollback didn't work" | see [failure-runbooks#rollback-failure](failure-runbooks.md#rollback-failure) | follow the runbook |

## Assisting with a stuck release

1. Read the release state, last decision, last operation.
2. Check provider observed state (read-only).
3. If an operation is orphaned, requeue it (audited).
4. If state is inconsistent, pause the release and document.

Never "fix" by editing the database directly; use product actions so audit stays complete.

## Escalation to engineering

When: provider behaves unexpectedly, a state machine invariant is violated, or the same issue recurs. Include release id, window, decision and operation ids.

## Acceptance criteria

- Support actions limited to the list above.
- Every support action that mutates state is audited.
- No customer decision made by support.

## Related documents

- [release-recovery](../08-release-management/release-recovery.md)
- [kill-switch-workflow](../08-release-management/kill-switch-workflow.md)
