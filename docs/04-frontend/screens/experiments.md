# Screens — Experiment Lab

Covers: **Experiment list** (`/app/experiments`), **Experiment detail** (`/app/experiments/:experimentId`).

## Availability

Gated by the ReleaseMind feature flag `releasemind_experiments`. When off, the route renders a "not enabled" state and the nav item is hidden.

## 1. Experiment list

- **Purpose:** show which experiments are running, their exposure and their current comparative result.
- **Target user:** product engineer, release manager.
- **Hierarchy:** title + filters (status, project) → table: name, feature, variants, exposure split, primary metric delta, window, status.
- **Layout:** `T-list`.
- **Components:** `DataTable`, `VariantPills`, `DeltaCell` (value + direction + sample), `ConfidenceNote`.
- **Data:** `GET /experiments?project_id=&status=` → `{ id, name, feature_key, variants[], exposure, primary_metric, control_value, treatment_value, window, status }`.
- **APIs:** `GET /experiments`.
- **Loading:** 5 skeleton rows.
- **Empty:** "No experiments. Experiments compare exposure cohorts on a metric you choose." + create (roadmap) or "Learn more".
- **Error:** panel + retry.
- **Permissions:** `release:read`.
- **Responsive:** table → cards.
- **Interactions:** row opens detail; delta cell tooltip shows absolute values and sample sizes.
- **Acceptance:** no delta is shown without sample size; no significance claim is displayed (v1 shows comparison only).

## 2. Experiment detail

- **Purpose:** compare control and treatment over the experiment window with honest uncertainty.
- **Target user:** product engineer, release manager.
- **Hierarchy:** header (name, feature, status, window) → primary metric comparison (paired bars + delta) → secondary metrics table → exposure over time → methodology note.
- **Layout:** `T-full` charts, then a two-column metrics table.
- **Components:** `CompareBars`, `MetricDeltaTable`, `ExposureChart`, `MethodologyNote`, `SampleWarning`.
- **Data:** per variant `{ count, conversions, conversion_rate, mean_latency, error_rate }` per window; totals.
- **APIs:** `GET /experiments/{id}`, `GET /releases/{id}/telemetry?compare=true`.
- **Loading:** chart frames + table skeleton.
- **Empty:** "No exposure recorded yet for this experiment."
- **Error:** partial data → show available variant with a "control unavailable" note rather than a false comparison.
- **Permissions:** `release:read`.
- **Responsive:** charts stack; table → per-metric cards.
- **Interactions:** window selector; toggle absolute vs rate; expand methodology.
- **Acceptance:** the methodology note states that results are descriptive, not statistically tested, and warns when sample sizes differ by more than 3×; control and treatment series are never mixed with application-wide data.

## Design constraints

- No confetti, no "winner" badges; results are presented as engineering evidence.
- Percentages always carry the denominator.
- Colour: treatment accent, control neutral; delta uses success only when the metric improves, with the direction stated in text.
