# Observability Overview

## Purpose

Define what ReleaseMind observes about itself (platform observability) versus what it observes about releases (production telemetry), and keep the two strictly separate.

## Scope

Both domains at a map level. Details in sibling documents.

## Two domains

| Domain | Question | Storage | Documents |
| --- | --- | --- | --- |
| Platform observability | Is ReleaseMind working? | logs, traces, metrics to OTLP/Better Stack | [structured-logging](structured-logging.md), [distributed-tracing](distributed-tracing.md), [service-metrics](service-metrics.md) |
| Release telemetry | Is the released change healthy? | PostgreSQL (`telemetry_events`, `telemetry_windows`) | [telemetry-ingestion](telemetry-ingestion.md), [metric-calculation](metric-calculation.md) |

They must never be conflated: a successful platform (no errors in our own logs) says nothing about whether a customer's payment failure rate rose.

## Pillars

| Pillar | Tool | Retention |
| --- | --- | --- |
| Logs | stdout JSON → Better Stack | plan-dependent (days) |
| Traces | OTLP → backend | plan-dependent (days) |
| Metrics | OTLP counters/histograms | plan-dependent |
| Release telemetry | PostgreSQL | 30 days raw, 180 days windows |
| Audit | PostgreSQL | 24 months |
| Uptime | Better Stack monitors | plan-dependent |

## Signals that matter most

| Signal | Why |
| --- | --- |
| Outbox lag | releases stall silently otherwise |
| Verification failures | the product's core claim |
| Provider error rate | external dependency health |
| Window-to-decision latency | evidence freshness |
| Ready probe failures | availability |
| Auth error rate | Clerk/JWKS issues |

## Golden rules

1. Every state change is audited (product observability).
2. Every external call is traced with timing.
3. No metric label carries user or release ids (cardinality).
4. Missing evidence is `unknown`, never zero.
5. Logs never contain secrets or PII.

## Dashboards (conceptual)

- **Release funnel:** created → started → verified per stage → completed/rolled back.
- **Orchestrator health:** command rate, duration, failures, verification results.
- **Evidence health:** windows closed late, insufficient samples, sources.
- **Dependency health:** provider error rates and breaker states.

## Dependencies

[opentelemetry-integration](../07-integrations/opentelemetry-integration.md).

## Acceptance criteria

- Each signal above has a metric or log and an alert where appropriate.
- Platform observability never feeds release decisions.

## Related documents

- [alerting](alerting.md)
- [service-level-objectives](../14-operations/service-level-objectives.md)
