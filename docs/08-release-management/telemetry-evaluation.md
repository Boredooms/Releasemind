# Telemetry Evaluation

## Purpose

Describe the pipeline from raw events to a decision, and the rules that keep it honest.

## Scope

Pipeline orchestration. Math in [metric-calculation](../09-observability/metric-calculation.md); thresholds in [guardrail-engine](guardrail-engine.md).

## Pipeline

```mermaid
flowchart LR
  A[Events] --> B[Validate + attribute]
  B --> C[Store raw]
  C --> D[Window counters]
  D --> E{window closed?}
  E -->|no| D
  E -->|yes| F[Compute metrics]
  F --> G[Evaluate guardrails]
  G --> H[Decision + audit]
  H --> I{result}
  I -->|pass| J[Propose next stage]
  I -->|block| K[Pause]
  I -->|unknown| L[No advance]
```

## Attribution requirements

| Level | Fields | Usable for a decision |
| --- | --- | --- |
| Release | `release_id` (+ `variant`) | ✅ |
| Project | `project_id` only | ❌ (shown as application-wide context) |
| Unattributed | neither | ❌ |

A decision uses **only** release-attributed events from the stage window.

## Source rules

| Source | Demo | Production decision |
| --- | --- | --- |
| `application` | allowed | ✅ |
| `integration` (e.g. from APM) | allowed | ✅ if attributed |
| `synthetic` | encouraged | ❌ on protected checks → `UNKNOWN` |
| `mixed` | — | ❌ on protected checks → `UNKNOWN` |

This is the anti-fabrication rule: the demo's synthetic data cannot pass a production guardrail.

## Window semantics

| Property | Rule |
| --- | --- |
| Alignment | from `window_started_at` of the stage |
| Length | stage override or release default |
| Close | by the telemetry engine's closer (leader-locked) |
| Late events | within ±5 min accepted; counted into the window they belong to if still open, else into a correction counter and flagged |
| Recompute | allowed before the decision is consumed; after a decision exists, recomputation creates a new decision version (never edits) |

## Decision timing

```text
window_end → closer (≤ 10 s) → metrics → outbox → orchestrator (≤ 5 s) → decision
```

Budget: 30 s from window end to decision. Monitor `window_to_decision_seconds`.

## Insufficient evidence

| Condition | Decision | UI |
| --- | --- | --- |
| `sample_count < minimum` | `unknown` | "Insufficient evidence: 12 of 100 required events" |
| no events at all | `unknown` | "No attributed events — check SDK wiring" |
| metric missing | `unknown` | "Metric unavailable: p95" |
| window missed (closer down) | `unknown` | "Window not closed" + alert |

## Comparing control and treatment

When control events exist:

| Field | Calculation |
| --- | --- |
| `treatment_rate` | failures / treatment count |
| `control_rate` | failures / control count |
| `delta` | treatment − control |
| `relative_change` | delta / control (null when control = 0) |

Decision logic in v1 uses **absolute thresholds** on treatment metrics only. Relative comparison is informational. Rationale: small control cohorts produce unstable ratios; statistical testing is roadmap.

## Reproducibility

Each decision stores `inputs_hash` ([guardrail-engine](guardrail-engine.md)). An operator can recompute and compare. A mismatch is a defect and blocks releases from being re-evaluated with different results.

## Failure handling

| Failure | Effect |
| --- | --- |
| Telemetry engine down | no windows close; release stalls at stage (safe) |
| Orchestrator down | windows accumulate; decisions computed on recovery |
| Metrics compute error | `unknown` with reason, alert |
| Provider (Flagsmith) down | decisions still computed; application blocked |

## Testing

20 scenarios in [testing-strategy](../11-testing/testing-strategy.md) cover healthy, insufficient, block, late events, duplicate events and window closure.

## Dependencies

[aggregation-windows](../09-observability/aggregation-windows.md).

## Acceptance criteria

- No decision consumes unattributed or synthetic (in production) data.
- `unknown` never advances a release.
- Window-to-decision within 30 s under normal load.

## Related documents

- [sample-sufficiency](../09-observability/sample-sufficiency.md)
- [event-attribution](../09-observability/event-attribution.md)
