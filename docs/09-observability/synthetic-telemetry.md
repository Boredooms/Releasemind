# Synthetic Telemetry

## Purpose

Define how demonstration and test telemetry is generated, labelled and prevented from masquerading as real evidence.

## Scope

`source=synthetic` events. Policy in [ADR-019](../adr/adr-019-synthetic-telemetry-strategy.md).

## Rules

1. Every synthetic event carries `source = "synthetic"`.
2. Windows compute `source` as the dominant source; a mix of real and synthetic yields `mixed`.
3. In `APP_ENV=production`, protected checks refuse `synthetic`/`mixed` → decision `unknown` with `reason: synthetic_in_production`.
4. In `local`/`staging`, synthetic data may produce `pass`/`block` so the demo works end to end.
5. The UI badges any window whose source is not `application` as `SYNTHETIC`/`MIXED` in the chart header and metric cards.

## Generator

The demo generator (`POST /api/v1/projects/{id}/synthetic-telemetry`, gated by `releasemind_synthetic_generator`) creates events for the active stage:

| Profile | Success rate | Failure rate | P95 target | Samples |
| --- | --- | --- | --- | --- |
| healthy | 99.2 % | 0.8 % | 280 ms | 1 000 |
| regression | 97.6 % | 2.4 % | 620 ms | 1 000 |

Implementation rules:

- Deterministic PRNG seeded by `(release_id, window_start)` so repeated runs are identical.
- Latencies drawn from a log-normal distribution parameterised to hit the target p95 within ±5 %.
- Failures distributed uniformly across the window, not clustered at the end.
- Events sent through the **real ingest API** (not inserted directly) so attribution and validation are exercised.
- Business event types taken from `projects.settings.business_metric` mapping.

## Labelling in data

`source` column on events and windows; the API returns it; charts badge it; the autopsy marks synthetic windows.

## What synthetic data may never do

- Justify a production stage advance.
- Appear in an incident's causal evidence without a label.
- Be counted as control data unless explicitly generated as `variant=control`.

## Testing

- Generator determinism: same seed → identical aggregate.
- Production env refuses synthetic decisions.
- UI badge present for every synthetic window (snapshot test).

## Dependencies

[telemetry-ingestion](telemetry-ingestion.md).

## Acceptance criteria

- Zero unlabeled synthetic events.
- Demo reproduces exactly 99.2 %/0.8 %/280 ms and 2.4 %/620 ms within tolerance.
- Production guardrails ignore synthetic data.

## Related documents

- [mvp-definition](../01-product/mvp-definition.md)
- [ADR-019](../adr/adr-019-synthetic-telemetry-strategy.md)
