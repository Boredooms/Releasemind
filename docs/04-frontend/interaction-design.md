# Interaction Design

## Purpose

Define how the user performs the critical operations: commands, confirmations, optimistic states, and error recovery.

## Scope

Interaction patterns. Visual spec in [frontend-design](frontend-design.md).

## Command lifecycle

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Submitting: click
    Submitting --> Accepted: 202
    Submitting --> Failed: 4xx/5xx
    Accepted --> InProgress: refresh shows applying
    InProgress --> Verified: refresh shows active + verified
    InProgress --> Blocked: refresh shows paused
    Failed --> Idle: show error panel
```

Rules:

- The button disables for the request duration and shows "Sending…" with a spinner-less label.
- On `202`, the UI switches to the authoritative stage state via refetch (poll every 3 s for 60 s, then 10 s) — never a local fake transition.
- The toast says "Advance accepted — applying", not "Advanced".
- Verified state requires `verified_at` from the server.

## Confirmation patterns

| Operation | Confirmation |
| --- | --- |
| Start release | none (reversible by pause) |
| Advance | Approval dialog if policy requires; direct with reason field otherwise |
| Pause | inline confirm with reason (required) |
| Resume | none |
| Rollback | dialog with target result, requires approval route or typed reason |
| Kill switch | dialog requiring typing the feature key; states blast radius |
| Delete project | typed project name; explains soft delete |
| Disconnect integration | explains effect on active releases |

## Inline editing

| Surface | Pattern |
| --- | --- |
| Release name / description (draft only) | inline field, save on blur with undo toast |
| Stage percentages (draft) | stepper inputs with live validation, save explicit |
| Thresholds | form with `If-Match` ETag; conflict shows current values and asks to reload |

No inline editing of anything after `running`.

## Optimistic updates

Allowed only for: table row selection, filter chips, sidebar collapse, approval queue row removal after decision (with rollback on error). Never for exposure values, stage status or verification badges.

## Polling and refresh

| Surface | Strategy |
| --- | --- |
| Release detail while `applying` | 3 s poll, max 60 s |
| Observatory open | 30 s refetch with visible timestamp |
| Approvals queue | 60 s |
| Dashboards | 60 s |
| Audit and timeline | manual only |

## Error recovery interactions

| Error | Interaction |
| --- | --- |
| Validation 422 | inline field errors + summary; focus first invalid |
| Conflict 409 | panel explaining the current state + "Reload" primary |
| Approval expired | banner + "Request new approval" action |
| Provider unavailable | banner + "Retry now" and auto-retry countdown |
| 5xx | error panel with code, copy, retry |

## Notifications policy

| Event | Channel |
| --- | --- |
| Approval requested | email + in-app badge |
| Approval decided | email to requester + toast |
| Release paused | email + persistent banner |
| Verified | in-app only |
| Drift detected | email to admins + banner |
| Incident opened | email to admins |

## Focus management

- Opening a dialog/drawer moves focus to the first meaningful control (or the dialog title for destructive ones).
- Closing returns focus to the trigger.
- After a successful command, focus moves to the updated status element so screen readers announce it.

## Dependencies

[frontend-design](frontend-design.md).

## Acceptance criteria

- No fake success state exists anywhere (grep for optimistic status writes).
- Every confirmation in the table implemented with the stated requirement.
- Focus returns correctly in all dialog tests.

## Related documents

- [frontend-error-handling](frontend-error-handling.md)
- [animation-guidelines](animation-guidelines.md)
