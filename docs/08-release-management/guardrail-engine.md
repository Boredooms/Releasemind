# Guardrail Engine

## Purpose

Specify deterministic evaluation of telemetry against policy: inputs, algorithm, outputs and the `UNKNOWN` state.

## Scope

Evaluation only. Metric computation in [metric-calculation](../09-observability/metric-calculation.md).

## Contract

```text
evaluate(window_metrics, policy_snapshot, stage_overrides) -> Decision
```

Pure function. No I/O, no clock, no randomness. Same inputs → same outputs, verifiable by hash.

## Inputs

| Input | Type | Source |
| --- | --- | --- |
| `payment_failure_rate` | percent (0–100) | window |
| `error_rate` | percent | window |
| `p95_latency_ms` | integer | window |
| `sample_count` | integer | window |
| `sufficient` | boolean | window |
| thresholds | four numbers + minimum samples | policy snapshot ⊕ stage overrides |
| `telemetry_source` | `application`/`synthetic`/`mixed` | window |
| `protected_checks` | list | policy snapshot |

## Algorithm

```text
if sample_count < minimum_sample_count or not sufficient:
    return UNKNOWN(reason = "insufficient_samples", observed = sample_count)

checks = [
  check("payment_failure_rate", observed, max_payment_failure_rate, LTE),
  check("error_rate",         observed, max_error_rate,         LTE),
  check("p95_latency",        observed, max_p95_latency_ms,     LTE),
  check("sample_sufficiency", sample_count, minimum_sample_count, GTE)
]

failed = checks.filter(c -> !c.passed)

if failed.is_empty(): return PASS(checks)
else:                 return BLOCK(checks, failed)
```

Notes:

- `UNKNOWN` precedes threshold evaluation: an insufficient window cannot produce `PASS` or `BLOCK`.
- All checks are evaluated (no short-circuit) so the decision carries a complete picture.
- `mixed` source on a protected check yields `UNKNOWN` in production (see ADR-019) — synthetic data cannot justify a production gate.
- A missing metric (null) on a protected check yields `UNKNOWN` with `reason = "metric_missing"`.

## Decision object

```json
{ "result": "block",
  "reason": "threshold_exceeded",
  "checks": [
    { "name": "payment_failure_rate", "observed": 2.4, "threshold": 1.5, "comparator": "lte", "passed": false },
    { "name": "error_rate", "observed": 2.6, "threshold": 2.0, "comparator": "lte", "passed": false },
    { "name": "p95_latency", "observed": 620, "threshold": 500, "comparator": "lte", "passed": false },
    { "name": "sample_sufficiency", "observed": 1000, "threshold": 100, "comparator": "gte", "passed": true }
  ],
  "inputs_hash": "sha256:…",
  "evaluator_version": "1.0.0" }
```

## Inputs hash

```text
inputs_hash = sha256(
  policy_snapshot_hash || "|" ||
  round(payment_failure_rate, 4) || "|" ||
  round(error_rate, 4) || "|" ||
  p95_latency_ms || "|" ||
  sample_count || "|" ||
  telemetry_source || "|" ||
  evaluator_version
)
```

Rounding rule: percentages to four decimals, latency to integer milliseconds. Fixed field order. This makes recomputation possible for auditors.

## Stage overrides

| Field | Overridable |
| --- | --- |
| `max_payment_failure_rate` | yes |
| `max_error_rate` | yes |
| `max_p95_latency_ms` | yes |
| `minimum_sample_count` | yes |
| approval/rollback settings | no |

Overrides may only **tighten** relative to the policy in the direction that matters: raising a maximum is forbidden after the release starts (snapshot). Within a draft, any valid value is allowed.

## Determinism tests

| Test | Expectation |
| --- | --- |
| Same inputs twice | identical decision and hash |
| Recompute from stored inputs | identical decision |
| Float boundary (value == threshold) | `passed = true` (LTE inclusive) |
| Sample exactly at minimum | sufficient |
| Missing metric | `UNKNOWN` |
| Mixed source in production | `UNKNOWN` |

## Failure and staleness

| Condition | Decision |
| --- | --- |
| No window for the stage window | no decision (null); the operator sees "waiting" |
| Window older than 2 × length at decision time | treated as stale: `UNKNOWN` if `require_fresh_evidence` (default true) |
| Metric computation partial | `UNKNOWN` with `metric_missing` |

## Observability

`guardrail_evaluations_total{result}`, `guardrail_blocks_total{check}`, `evaluation_duration_seconds` (should be microseconds).

## Dependencies

[telemetry-evaluation](telemetry-evaluation.md), [ADR-017](../adr/adr-017-deterministic-guardrail-engine.md).

## Acceptance criteria

- Function is pure and property-tested.
- `UNKNOWN` reachable and never converted to `PASS` anywhere.
- Hash reproducible across releases of the evaluator (version in the hash).

## Related documents

- [sample-sufficiency](../09-observability/sample-sufficiency.md)
- [synthetic-telemetry](../09-observability/synthetic-telemetry.md)
