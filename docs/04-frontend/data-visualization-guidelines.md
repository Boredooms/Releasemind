# Data Visualization Guidelines

## Purpose

Define charts that communicate real engineering information, with explicit data contracts, so no visual is disconnected from the API.

## Scope

All charts. Component inventory in [component-library](component-library.md). Metrics math in [metric-calculation](../09-observability/metric-calculation.md).

## Rules

1. **Every chart has a data source path** documented here; no decorative series.
2. **No chart without a reference line or comparison** (threshold, previous window, or control cohort).
3. **Window always visible** in the subtitle: "Last 6 h · 5 min windows".
4. **Sample count visible** or available in the tooltip; low counts render a muted warning band.
5. **Synthetic data labelled** with a `SYNTHETIC` badge in the chart header.
6. **Empty is empty**: zero attributed points shows "No attributed data" — never a flat zero line.
7. **Colour follows** [colour-system](colour-system.md): treatment accent, control neutral dashed, threshold danger dashed.

## Chart catalogue and contracts

| Chart | Endpoint | Fields used | Min points | Interaction |
| --- | --- | --- | --- | --- |
| Rollout timeline | `GET /releases/{id}/timeline` | stage events | 1 | hover stage → evidence |
| Exposure distribution | `GET /releases/{id}/telemetry` | `treatment_count`, `control_count` per window | 1 | hover → counts + ratio |
| Error rate series | same | `error_rate`, `threshold` | 2 | brush range → window detail |
| Latency percentiles | same | `p50`, `p95`, `p99`, `max_p95` | 2 | toggle series |
| Request volume | same | `count_total` | 2 | — |
| Guardrail matrix | `GET /decisions?release_id=` | check × window status | 1 | cell click → decision |
| Approval timeline | `GET /releases/{id}/timeline` | approval events | 1 | — |
| Release event stream | `GET /releases/{id}/timeline` | all events | 1 | click → event detail |
| Control vs treatment | `GET /releases/{id}/telemetry?compare=true` | paired metrics | 1 | table toggle |
| Incident correlation | `GET /incidents/{id}` + telemetry | incident window overlay | 1 | — |

## Chart types by question

| Question | Type | Never |
| --- | --- | --- |
| How did a metric change over time? | line | pie |
| What is the current distribution? | horizontal bar | 3D |
| Did we pass each check per window? | matrix/heatmap | gauge |
| When did events happen? | timeline | word cloud |
| How do two cohorts compare? | paired bars + delta | stacked area |

## Axis and scale

- Y axis starts at 0 for counts and rates; latency may start at 0 always (do not truncate) to avoid exaggerating variance.
- Time axis: local formatting with UTC note in the caption.
- Max 6 x-axis ticks; label with time only, date in the caption when the range crosses midnight.
- Percentages as `%` with one decimal; latency in `ms`.

## Annotation layer

Mark on the timeline: approval granted, stage applied, verification, pause, rollback, incident start/end. Annotations are vertical rules with 11 px labels, never overlapping (stagger into two lanes).

## Accessibility

Each chart is wrapped in `ChartFrame` providing:

- `role="img"` with an `aria-label` summarising the trend ("Payment failure rate stayed below the 1.5 % threshold for 12 windows, then reached 2.4 %").
- A hidden (expandable) data table with the same values.
- Keyboard access to tooltips via focusable points.

## Performance

- Downsample to ≤ 400 points per series (largest-triangle or bucket average) with a note in the caption when downsampled.
- Render on canvas only above 1 000 points; otherwise SVG.
- Debounce resize; no animation on refetch.

## Anti-patterns

| Banned | Reason |
| --- | --- |
| Decorative sparkline in a card without scale | implies data that is not there |
| Dual y-axis | misleads comparisons |
| Area fills > 12 % opacity | hides gridlines and overlaps |
| Rainbow series colours | no semantic meaning |
| Animated line drawing | delays reading |

## Dependencies

[colour-system](colour-system.md), [telemetry-api](../05-api/telemetry-api.md).

## Acceptance criteria

- Every chart in the catalogue resolves to a documented endpoint and fields.
- Empty/unknown states implemented.
- Accessible alternative present.

## Related documents

- [screens/observatory](screens/observatory.md)
- [metric-calculation](../09-observability/metric-calculation.md)
