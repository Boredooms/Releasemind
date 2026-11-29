# ADR-017: Deterministic, threshold-based guardrail engine

## Status

Accepted — 2026-11-28.

## Context

Decisions to advance or block could be rule-based, statistical, or model-based. Advance decisions change customer production exposure, so they must be explainable, reproducible and auditable.

## Decision

Evaluate guardrails deterministically from numeric thresholds over a closed window: `payment_failure_rate ≤ 1.5`, `error_rate ≤ 2.0`, `p95_latency ≤ 500 ms`, `sample_count ≥ 100`, plus stage overrides that may only tighten. Output is `pass | block | unknown` with the inputs, comparator and thresholds stored with the decision.

## Rationale

- Reproducible: same inputs → same decision, verifiable after the fact.
- Explainable to a customer in one sentence per check.
- No statistical assumptions required at low sample counts.
- `unknown` is first-class, so missing data never reads as healthy.

## Consequences

| Positive | Negative |
| --- | --- |
| Auditable, explainable decisions | less sensitive than statistical tests |
| Simple to test exhaustively | requires a configured business metric |
| Safe defaults at low volume | cannot detect subtle regressions with few samples |

Non-goals: significance testing, anomaly detection, AI-based judgement. Those belong to advisory analysis (ADR-020), never to the authorisation to advance.

Rejected: ML risk scoring (unexplainable), auto-tuning thresholds (unsafe), human-only judgement (inconsistent, unauditable).

## Related

- [guardrail-engine](../08-release-management/guardrail-engine.md)
- [metric-calculation](../09-observability/metric-calculation.md)
