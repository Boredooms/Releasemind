# Observability Cost Control

## Purpose

Keep observability within budget without losing the signals that protect releases.

## Scope

Logs, traces, metrics volume decisions.

## Levers

| Lever | Setting | Saving |
| --- | --- | --- |
| Head sampling | 10 % production | ~90 % trace volume |
| Orchestrator sampling | 100 % (low volume) | negligible cost, high value |
| Log level | `info` in production | removes debug noise |
| No per-event ingest logs | enforced by review | avoids 2 M lines/day |
| Metric label discipline | bounded cardinality | avoids storage blowups |
| Retention | provider default + DB retention rules | bounded |
| No request-body logging | policy | smaller lines |
| Error-only trace retention | sampler | high value per byte |

## Budgets

| Signal | Monthly budget (demo) |
| --- | --- |
| Logs | ≤ 500 MB total |
| Traces | ≤ 2 M spans |
| Metrics | ≤ 20 series per service |
| Provider plan cost | within chosen tier |

## Monitoring the monitor

- Weekly check: log volume per service, span count, top-10 log messages.
- Alert if a service exceeds 2× its expected log volume (indicates a loop).
- Review sampling after any incident where traces were insufficient.

## What we never cut

- Orchestration command traces.
- Verification results.
- Outbox/job lag metrics.
- Error logs.

## Cost vs evidence trade-off

Release evidence lives in PostgreSQL, not in the observability backend. That is deliberate: retention of release evidence is a product requirement (24 months of audit), while platform traces are operational and short-lived.

## Dependencies

[observability-overview](observability-overview.md).

## Acceptance criteria

- Sampling configuration matches this document.
- Volume reviewed weekly during the build.
- No release-evidence data depends on the observability backend.

## Related documents

- [cost-management](../14-operations/cost-management.md)
