# ADR-019: Labelled synthetic telemetry for demonstration and testing

## Status

Accepted — 2026-11-28.

## Context

The product's value is only visible with telemetry flowing. Real traffic does not exist during development, demos or early onboarding, yet a demo must show a healthy window passing and a regression blocking.

## Decision

Provide a deterministic synthetic generator that sends events through the real ingest API with `source = "synthetic"`. Windows record their dominant source (`application | synthetic | mixed`). In `APP_ENV=production`, guardrails refuse synthetic or mixed evidence and return `unknown` (`reason: synthetic_in_production`). The UI badges every non-application window.

## Rationale

- Demos and tests need reproducible numbers (99.2 %/0.8 %/280 ms healthy; 2.4 %/620 ms regression).
- Sending through the real API exercises attribution, dedupe and metrics.
- Hard production refusal prevents the worst failure: fake safety authorising a real rollout.

## Consequences

| Positive | Negative |
| --- | --- |
| Reproducible demo and tests | generator can be misused if labelling is bypassed |
| No separate metrics path | production still needs real instrumentation |
| Honest UI labelling | requires `source` discipline everywhere |

Rules: determinism by seed; uniform failure distribution; no direct row inserts; synthetic data never satisfies a production decision.

Rejected: seeding the database directly (bypasses validation), hiding synthetic data entirely (demo impossible), allowing synthetic in production with a warning (a warning is not a control).

## Related

- [synthetic-telemetry](../09-observability/synthetic-telemetry.md)
- [telemetry-simulation-testing](../11-testing/telemetry-simulation-testing.md)
