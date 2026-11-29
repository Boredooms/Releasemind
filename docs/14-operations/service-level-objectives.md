# Service Level Objectives

## Purpose

Define internal SLOs so reliability work has targets without overpromising.

## Scope

Platform SLOs.

## SLOs (v1, internal)

| SLO | Target | Measurement |
| --- | --- | --- |
| API availability | 99.0 % / 30 days | external ready probes |
| API latency (p95, reads) | < 300 ms | server histogram |
| Ingest availability | 99.0 % | external probe |
| Ingest latency (p95, batch) | < 400 ms | server histogram |
| Command completion | 99 % within 60 s | orchestrator metric |
| Evidence freshness | 99 % of windows closed within 2× interval | `window_close_lag_seconds` |
| Verification correctness | 100 % (no unverified "applied") | invariant test + audit |
| Notification delivery | 95 % delivered or retried within 5 min | Resend logs |

Verification correctness is not an SLO: it is an invariant. A single violation is an incident regardless of percentage.

## Error budget

30-day budget = 1 % of the availability target (~7.2 h). Policy:

| Budget consumed | Action |
| --- | --- |
| < 50 % | normal |
| 50–75 % | review recent changes, defer risky deploys |
| 75–100 % | freeze feature work, fix reliability |
| exhausted | incident review required before further deploys |

## Reporting

Monthly: SLO attainment, budget consumed, incidents, and whether any SLO is unmeasurable (which itself is a problem to fix).

## Anti-gaming rules

- No excluding legitimate failures from availability.
- No changing an SLO mid-month to look better; changes take effect next period and are recorded.
- Cold starts count as unavailability for the probe unless documented as expected for a plan tier.

## Acceptance criteria

- Each SLO has a measurement source and a dashboard.
- Budget policy followed.
- Monthly report produced.

## Related documents

- [uptime-and-sla-strategy](../12-deployment/uptime-and-sla-strategy.md)
- [service-metrics](../09-observability/service-metrics.md)
