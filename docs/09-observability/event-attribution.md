# Event Attribution

## Purpose

Define what makes an event usable as release evidence.

## Scope

Attribution levels and their effect on decisions.

## Levels

| Level | Fields present | Usable for a decision |
| --- | --- | --- |
| `release` | `release_id` (+ project via key) | yes |
| `release+stage` | plus resolved stage | yes, scoped to that stage |
| `project` | only project (key scope) | no — shown as application-wide context |
| `unattributed` | neither | no |

## Rules

1. An event is attributed to a release only when `release_id` belongs to the API key's project.
2. Stage attribution uses the release's stage windows at `occurred_at`; if the event falls outside any stage window (before start, after completion), it is attributed to the release but to no stage.
3. Metrics for a decision include only events whose `stage_id` matches the evaluated stage.
4. Events arriving more than one window late are excluded from that window's decision and counted as `late_events`.

## Control vs treatment

| Field | Meaning |
| --- | --- |
| `variant=control` | identity did not receive the change (customer must send this) |
| `variant=treatment` | identity received it |
| `variant` absent + release present | default treatment |

If a project sends no control events, control metrics are `null` and the UI states "control cohort not instrumented".

## Application-wide context

Project-level metrics are computed separately and displayed only in the Command Center health panel, clearly labelled "application-wide — not release evidence". They can never satisfy a guardrail.

## Failure modes

| Mode | Symptom | Fix |
| --- | --- | --- |
| SDK not passing `release_id` | many unattributed events | UI warning "0 % attributed" |
| Release id mismatch (staging id in prod) | unattributed | validate at ingest, count |
| Clock skew | rejected as stale | NTP guidance |
| Version of SDK dropping `variant` | control null | upgrade guidance |

## Instrumentation warning

The Observatory shows an attribution banner when attributed events are < 50 % of project events for an active release, with a link to the SDK snippet. This prevents the classic "dashboard looks fine because nothing is attributed" failure.

## Testing

- Event with foreign project release id → rejected.
- Event outside stage windows → release-level only.
- Attribution banner threshold.
- Metrics exclude project-level events.

## Dependencies

[telemetry-event-contract](telemetry-event-contract.md).

## Acceptance criteria

- No decision consumes project-level events.
- Attribution percentage visible for active releases.
- Late events counted, not silently included.

## Related documents

- [telemetry-evaluation](../08-release-management/telemetry-evaluation.md)
