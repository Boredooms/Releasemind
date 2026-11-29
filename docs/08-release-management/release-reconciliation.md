# Release Reconciliation and Experiment Management

## Purpose

Define reconciliation of desired vs observed state across a release, and the v1 boundary of experiment support.

## Scope

Reconciliation procedure and experiment comparison scope.

## Reconciliation

### What is compared

| Object | Desired source | Observed source |
| --- | --- | --- |
| Segment split | active stage percentage | provider read |
| Feature override | enabled (segment mode) | provider read |
| Environment default | disabled (unless promotion) | provider read |
| Probe results | expected band | evaluation call |

### When

| Trigger | Frequency |
| --- | --- |
| Scheduled | every 15 min per active release |
| Manual | "Re-check now" (rate limited) |
| Post-recovery | after any orphaned operation |
| Pre-advance | a lightweight read before each advance (pre-read) |

### Outcomes

`in_sync`, `drift_detected` (classified), `unreachable`, `invalid_configuration` (mapping missing).

Never auto-correct on scheduled reconciliation: it pauses and informs ([flagsmith-drift-detection](../07-integrations/flagsmith-drift-detection.md)).

## Experiment management (v1 scope)

| Capability | v1 | Notes |
| --- | --- | --- |
| Compare treatment vs control metrics | ✅ | descriptive only |
| Exposure split over time | ✅ | from window counters |
| Conversion comparison | ✅ | if the customer sends conversion events |
| Statistical significance | ❌ | roadmap |
| Automatic winner selection | ❌ | never |
| Multi-variant (> 2) | ❌ | provider segments support it; ReleaseMind models two cohorts |

Experiments reuse release telemetry: an experiment is a release with `variant` events and a `releasemind_experiments` feature flag enabling the UI. Data contracts are identical, which prevents a second metrics pipeline.

### Honesty rules

- Show sample sizes with every comparison.
- Warn when control cohort is smaller than 10 % of treatment.
- Never label a delta "significant".
- Never recommend switching exposure based on a comparison.

## Testing

| Test | Expectation |
| --- | --- |
| Manual provider edit | drift in one cycle, release paused |
| Reconciliation of 20 releases | completes < 60 s |
| Experiment page with no control events | shows treatment-only note |
| Delta with tiny control | warning displayed |

## Dependencies

[flagsmith-verification](../07-integrations/flagsmith-verification.md).

## Acceptance criteria

- No automatic correction.
- Experiment UI never claims significance.
- Reconciliation budget met.

## Related documents

- [release-recovery](release-recovery.md)
- [screens/experiments](../04-frontend/screens/experiments.md)
