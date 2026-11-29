# Release Correlation

## Purpose

Define how telemetry, incidents and releases are joined into a defensible causal picture.

## Scope

Correlation logic. Autopsy rendering in [release-audit](release-audit.md).

## Correlation keys

| Join | Key |
| --- | --- |
| Event → release | `telemetry_events.release_id` |
| Event → stage | `telemetry_events.stage_id` (set at ingest when known, else resolved by window) |
| Decision → window | `(release_id, stage_id, window_start)` |
| Incident → release | `incidents.release_id` |
| Audit → release | `audit_logs.release_id` |
| Operation → stage | `release_operations.stage_id` |

## Incident creation rules

An incident is created automatically when:

1. A decision yields `block` for an active stage, or
2. Verification fails after retries, or
3. Drift classified `exposure_changed`/`feature_disabled`/`segment_deleted` is detected on an active release.

Deduplication: at most one open incident per `(release_id, trigger_check)`; a repeat block updates `opened_at` unchanged and appends to the timeline rather than creating a second incident.

## Temporal window

For an incident, the analysis window is `[min(stage start, incident start − 15 min), incident end + 15 min]`, capped at 24 h.

## Confidence language

| Evidence | Wording allowed |
| --- | --- |
| Incident started within 2 windows of a stage change, same feature | "correlated with" |
| Incident started outside that range | "may be unrelated" |
| No release active | "no release correlation" |

Never "caused by". Causality requires human analysis; the product states correlation and shows the evidence.

## Correlation display

The incident detail overlays: stage changes, approvals, decisions and the metric series. The release detail shows related incidents in the rail. Both link to the autopsy.

## Testing

- Block creates one incident; repeat block does not duplicate.
- Incident with no active release shows "no release correlation".
- Window boundaries computed correctly across midnight and timezones (UTC storage).

## Dependencies

[incidents-schema](../06-database/incidents-schema.md).

## Acceptance criteria

- Correlation never asserts causality.
- Dedupe rule enforced by a unique partial index or application check with test.
- All timestamps UTC.

## Related documents

- [release-audit](release-audit.md)
- [incident-response](../09-observability/incident-response.md)
