# Metric Calculation

## Purpose

Give exact formulas so metrics are reproducible and comparable.

## Scope

Window metrics used by guardrails and charts.

## Definitions

| Term | Definition |
| --- | --- |
| `N` | events attributed to the stage window |
| `S` | events with `success = true` |
| `P` | events whose type matches the business metric (e.g. `payment.*`) |
| `Pf` | `P` with `success = false` |
| `L` | list of `latency_ms` values (non-null) |

## Formulas

```text
error_rate            = (N - S) / N * 100            (percent; null if N = 0)
payment_failure_rate  = Pf / P * 100                 (percent; null if P = 0)
p50_latency_ms        = nearest_rank(L, 0.50)
p95_latency_ms        = nearest_rank(L, 0.95)
p99_latency_ms        = nearest_rank(L, 0.99)
exposure_ratio        = treatment_count / (treatment_count + control_count)
unique_identities     = count(distinct identity_hash) where not null
```

`nearest_rank(values, p) = sorted[ceil(p * len) - 1]`, with `len ≥ 1`. For `len = 100`, `p95` is the 95th smallest value. This is documented explicitly because percentile methods differ and guardrail thresholds depend on it.

## Treatment vs control

Computed separately with the same formulas over `variant` subsets. Displayed side by side; the decision uses treatment only (v1).

## Rounding

| Metric | Stored as | Displayed |
| --- | --- | --- |
| Rates | `numeric(6,4)` percent (e.g. `0.8000`) | one decimal (`0.8 %`) |
| Latency | integer ms | integer ms |
| Counts | integer | grouped (`1 000`) |

## Nulls

A metric is `null` when its denominator is zero. Nulls propagate to `unknown` decisions — never to `0`.

## Worked example (healthy window)

Inputs: `N = 1000`, `S = 992`, `P = 1000`, `Pf = 8`, latencies with 95th value 280.

```text
error_rate           = (1000 - 992) / 1000 * 100 = 0.8 %
payment_failure_rate = 8 / 1000 * 100            = 0.8 %
p95_latency_ms       = 280 ms
```

Decision: all four checks pass → `pass`.

## Worked example (regression)

Inputs: `N = 1000`, `S = 976`, `Pf = 24`, p95 = 620.

```text
error_rate           = 2.4 %
payment_failure_rate = 2.4 %
p95_latency_ms       = 620 ms
```

Against defaults (1.5 %, 2.0 %, 500 ms): three checks fail → `block`.

## Recomputation

Metrics are recomputed from `telemetry_events` at window close and on demand. Recomputation overwrites the window row and must produce identical values for identical inputs (tested with a fixture of 10 000 events).

## Performance

Percentiles use an indexed sort over the window's latencies; at 10 000 events this is ~5 ms. Above 100 000 events per window, aggregation switches to a bounded histogram (documented as a scaling step).

## Testing

- Reference implementation compared against stored values for 20 synthetic windows.
- Boundary: single event window gives identical p50/p95/p99.
- Null denominators produce nulls and `unknown`.

## Dependencies

[telemetry-schema](../06-database/telemetry-schema.md).

## Acceptance criteria

- Formulas here match code exactly (reviewed together).
- Null handling never yields zero.
- Nearest-rank method documented in the UI tooltip.

## Related documents

- [latency-percentiles](latency-percentiles.md)
- [aggregation-windows](aggregation-windows.md)
