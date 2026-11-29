# Incident Response

## Purpose

Define how ReleaseMind's operators respond to platform incidents, distinct from customer release incidents.

## Scope

Operational process. Customer release incidents are product objects ([incidents-schema](../06-database/incidents-schema.md)).

## Severity

| Sev | Definition | Example |
| --- | --- | --- |
| SEV1 | platform unusable or unsafe | approvals impossible, false "applied" state |
| SEV2 | degraded | telemetry delayed, email failing |
| SEV3 | minor | a dashboard panel broken |

## Process

```mermaid
flowchart LR
  D[Detect] --> T[Triage]
  T --> M[Mitigate]
  M --> V[Verify]
  V --> R[Review]
```

| Step | Actions |
| --- | --- |
| Detect | alert or user report; open a channel |
| Triage | assign severity, name an incident lead, post status |
| Mitigate | follow runbook; prefer pausing releases over guessing |
| Verify | health endpoints green, verification working, no stuck operations |
| Review | blameless review within 5 business days; action items with owners |

## Safety-first rules

1. If provider state is uncertain, **pause** affected releases and say so.
2. Never re-run a rollout operation without reconciling first.
3. Never disable verification to "unblock" a deploy.
4. Communicate in product terms ("exposure changes are paused"), not internal jargon.

## Communication templates

- Initial: what is affected, what still works, next update time.
- Update: current status, ETA or blocker.
- Resolve: what happened, what changed, follow-ups.

## Post-incident

Record in the ops log; add or amend risks; update runbooks; add a regression test where possible.

## Dependencies

[alerting](alerting.md).

## Acceptance criteria

- Runbooks exist for every P1 alert.
- Review completed within 5 days for SEV1/SEV2.
- Action items tracked in [risk-register](../15-implementation/risk-register.md).

## Related documents

- [failure-runbooks](../14-operations/failure-runbooks.md)
