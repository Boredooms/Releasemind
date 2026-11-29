# Latency Percentiles

## Purpose

Fix the percentile method so latency thresholds mean the same thing everywhere.

## Scope

Latency metrics in windows and charts.

## Method

Nearest-rank on the sorted values of the window:

```text
p = 0.95; index = ceil(p * n) - 1; value = sorted[index]
```

For `n = 1000`, `p95` is the 950th smallest latency. No interpolation, no averaging of ranks. Chosen because it is easy to explain to an operator and identical across languages.

## Minimum sample guidance

| Samples | Reliability of p95 |
| --- | --- |
| < 20 | not reported (null) |
| 20–99 | report with "low sample" badge |
| ≥ 100 | normal |

`p99` requires ≥ 200 samples, otherwise `null`. This prevents a 10-request window from producing a confident-looking p99.

## Aggregation across windows

Never average percentiles. For a multi-window range, recompute from the underlying events, or take the max of window p95 values and label it "worst window". Charts display per-window values with a threshold line, not a single blended number.

## Latency sources

| Source | Value |
| --- | --- |
| `latency_ms` in the event | server-measured duration |
| Missing | excluded from percentile math, count reported |

## Edge cases

- All values equal → p50 = p95 = p99.
- Zero values → included (a 0 ms latency is data).
- Negative → rejected at ingest.
- Extreme outlier (600 s) → included but flagged in the UI; removal would hide real incidents.

## Testing

- Reference vector test: `[10,20,30,40,50]` → p50 = 30, p95 = 50.
- 1000 values: p95 equals the 950th.
- `n < 20` returns null.
- Range recompute equals per-window max for the worst case.

## Dependencies

[metric-calculation](metric-calculation.md).

## Acceptance criteria

- UI tooltip states the method.
- No averaged percentiles anywhere.
- Low-sample windows labelled.

## Related documents

- [data-visualization-guidelines](../04-frontend/data-visualization-guidelines.md)
