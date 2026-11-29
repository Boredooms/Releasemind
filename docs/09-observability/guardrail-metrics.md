# Guardrail Metrics

## Purpose

Define the exact metric set the guardrail engine evaluates and where each comes from.

## Scope

Four default checks plus optional extensions.

## Default checks

| Name | Formula | Comparator | Default threshold | Null when |
| --- | --- | --- | --- | --- |
| `payment_failure_rate` | business-failure events / business events × 100 | ≤ | 1.5 | no business events |
| `error_rate` | (N − S) / N × 100 | ≤ | 2.0 | N = 0 |
| `p95_latency` | nearest-rank p95 of `latency_ms` | ≤ | 500 ms | < 20 samples |
| `sample_sufficiency` | `count_total` | ≥ | 100 | never |

`payment_failure_rate` requires `projects.settings.business_metric` (e.g. `payment.failed`); without it, the check reports `unknown` rather than guessing.

## Optional checks (roadmap / opt-in)

| Name | Definition | Status |
| --- | --- | --- |
| `p99_latency` | nearest-rank p99 | available, off by default |
| `cockpit_conversion` | conversion rate vs baseline | roadmap |
| `custom_event_rate` | user-defined event ratio | roadmap |

Custom checks must be declared in the policy and computed by the same window pipeline; no ad-hoc SQL in the decision path.

## Threshold semantics

- Comparators are inclusive (`≤` passes when equal).
- Thresholds are per release via snapshot; stage overrides may tighten after start.
- Units are explicit in the check object (`unit: "percent" | "ms" | "count"`).

## Display

| Surface | Shows |
| --- | --- |
| Guardrail table | name, observed, threshold, comparator, pass/fail |
| Chart | line with dashed threshold |
| Decision detail | all checks with inputs hash |

## Testing

- Each metric tested with fixtures producing pass, fail and null.
- Comparator boundary equality.
- Missing business metric → `unknown`.

## Dependencies

[metric-calculation](metric-calculation.md).

## Acceptance criteria

- Every check has formula, comparator, unit and null condition documented.
- No check exists in code without a row here.

## Related documents

- [guardrail-engine](../08-release-management/guardrail-engine.md)
