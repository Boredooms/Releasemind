# Flagsmith Drift Detection

## Purpose

Detect and handle divergence between the configuration ReleaseMind last verified and what Flagsmith currently reports.

## Scope

Reconciliation job and drift classification. Detection of write mismatches is in [flagsmith-verification](flagsmith-verification.md).

## Why drift happens

- An engineer toggles a flag in the Flagsmith UI during an incident.
- Another tool or script updates the same segment.
- A rollback in Flagsmith is performed manually.
- A segment is renamed or deleted.
- Provider-side migrations change structure.

## Reconciliation loop

Runs in the maintenance worker every 15 minutes per active release (`running`, `awaiting_approval`, `paused`).

```mermaid
flowchart TD
  A[Select active releases] --> B[Read segment + feature state]
  B -->|error| E[Mark integration unreachable, alert]
  B --> C[Compare with last verified observed_state]
  C -->|equal| D[Update last_reconciled_at]
  C -->|different| F[Load audit events since last reconcile]
  F --> G{Audit explains change?}
  G -->|yes| D
  G -->|no| H[Classify + insert integration_drift]
  H --> I[Emit drift.detected]
  I --> J[Orchestrator pauses if exposure class]
```

The audit check prevents false positives when ReleaseMind itself changed the value (its own write is audited).

## Classification

| Class | Condition | Severity | Action |
| --- | --- | --- | --- |
| `exposure_changed` | split percentage differs from the active stage | high | pause release, alert approvers |
| `feature_disabled` | segment override disabled while stage active | high | pause + incident candidate |
| `segment_deleted` | 404 on mapped segment | high | pause, mark integration `partial` |
| `cosmetic` | description/name changed, split and override identical | low | record only |

## Record

```json
{ "class": "exposure_changed",
  "desired_state": { "segment_id": "812", "percentage": 10, "feature_enabled": true },
  "observed_state": { "segment_id": "812", "percentage": 100, "feature_enabled": true },
  "detected_at": "2026-11-29T12:15:00Z",
  "release_id": "…", "integration_id": "int_…" }
```

## Resolution

| Resolution | Trigger |
| --- | --- |
| `restored_by_system` | operator chooses "restore desired state", which creates a new apply operation |
| `fixed_by_user` | provider state matches desired again (verified by next reconcile) |
| `accepted` | operator accepts the divergence (e.g. intentional manual rollout), which updates the release's baseline and audits the acceptance |

Acceptance is deliberately explicit and requires `release:advance`. It must record a reason.

## Guard rails

1. Drift detection never writes to the provider automatically. It pauses and informs.
2. Restoration always goes through the normal apply path (approval rules still apply if the release is protected).
3. Drift records cannot be deleted; they are resolved.
4. Repeated drift (≥ 3 in 24 h for a release) escalates to an incident.

## Rate and cost

One read per active release per 15 minutes. For 20 active releases this is ~2 000 reads/day, comfortably within typical provider limits (confirm plan limits — `UNVERIFIED`).

Batching: releases sharing an integration are read sequentially with a 100 ms gap to avoid bursts.

## False positive prevention

| Cause | Mitigation |
| --- | --- |
| Accented/whitespace differences | canonical comparison |
| Eventual consistency | require two consecutive reads showing the same difference before alerting |
| ReleaseMind's own write | audit correlation check |
| Provider returns cached stale document | re-read once after 30 s |

## Observability

`drift_detected_total{class}`, `drift_open_count`, `reconcile_duration_seconds`, `reconcile_failures_total`. A dashboard panel shows open drifts per project.

## Testing

| Test | Expectation |
| --- | --- |
| Manual percentage change in staging | `exposure_changed` within one cycle, release paused |
| Description change | `cosmetic`, no pause |
| Segment deletion | `segment_deleted`, integration `partial` |
| ReleaseMind-initiated change | no drift (audit correlation) |
| Two consecutive reads disagree then agree | no alert |

## Dependencies

[maintenance-worker-service](../03-backend/maintenance-worker-service.md).

## Acceptance criteria

- No drift record without a stored diff.
- Pause occurs only for exposure classes.
- Acceptance requires a reason and is audited.

## Related documents

- [drift runbook](../14-operations/failure-runbooks.md)
- [source-of-truth-policy](../00-governance/source-of-truth-policy.md)
