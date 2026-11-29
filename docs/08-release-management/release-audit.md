# Release Audit

## Purpose

Define what the audit record and the autopsy report must contain so a release is reconstructible without the original operators.

## Scope

Audit content per release; storage in [audit-schema](../06-database/audit-schema.md).

## Required audit sequence

Every release must produce, at minimum:

| # | Action | Producer |
| --- | --- | --- |
| 1 | `release.created` | control-plane |
| 2 | `release.analyzed` | orchestrator |
| 3 | `release.started` | control-plane |
| 4 | per stage: `approval.requested`, `approval.approved`/`rejected`, `flagsmith.override.updated`, `flagsmith.state.verified` | control-plane/orchestrator |
| 5 | per window: `guardrail.evaluated` | orchestrator |
| 6 | `release.paused` (if any) | orchestrator |
| 7 | `release.rollback_started`, `release.rolled_back` (if any) | control-plane/orchestrator |
| 8 | `release.completed` or `release.failed` | control-plane/orchestrator |

A test asserts this sequence for the canonical demo scenario.

## Audit fields required

`occurred_at`, `actor_type`, `actor_id`, `action`, `subject`, `before`, `after`, `correlation_id`, `request_id` (where user-initiated).

## Autopsy report contents

| Section | Content |
| --- | --- |
| Header | release, project, environment, outcome, window |
| Summary | 3–5 factual lines (what changed, what happened, what was decided) |
| Timeline | merged audit/decisions/approvals with timestamps |
| Evidence | per-window metrics with thresholds, source labels |
| Decisions | each decision with checks and inputs hash |
| Operations | provider writes with verification results |
| Gaps | missing telemetry, expired data |
| Notes | human-authored lessons |

## Export

CSV audit export plus print-friendly autopsy. PDF generation is roadmap; the print stylesheet must produce a clean A4 document.

## Retention

Audit 24 months; autopsy retained with the release. Telemetry required by the report expires at 30 days, at which point the report marks `telemetry_expired = true` and keeps the numeric summary stored in its own JSON.

## Testing

- Canonical demo produces every expected action exactly once.
- Autopsy renders with expired telemetry.
- Export row count matches filtered view.

## Dependencies

[audit-api](../05-api/audit-api.md).

## Acceptance criteria

- Every transition has an audit row (enforced by repository helper).
- Autopsy contains no unverifiable claims.
- Expired evidence is labelled, not omitted.

## Related documents

- [audit-security](../10-security/audit-security.md)
- [incidents-schema](../06-database/incidents-schema.md)
