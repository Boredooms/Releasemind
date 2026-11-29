# Alerting

## Purpose

Define which conditions alert, at what severity, and what the receiver must do.

## Scope

Platform alerts. Product notifications (email) are separate.

## Alert catalogue

| ID | Condition | Severity | Runbook |
| --- | --- | --- | --- |
| A1 | `ready` failing 2× (any web service) | P1 | [failure-runbooks](../14-operations/failure-runbooks.md#service-down) |
| A2 | Orchestrator heartbeat missed 3× | P1 | same |
| A3 | `outbox_lag_seconds > 300` | P1 | #outbox-lag |
| A4 | `verification_total{result="mismatch"}` ≥ 3 / 30 min | P1 | #verification-failure |
| A5 | Provider error rate > 5 % / 5 min | P2 | #provider-outage |
| A6 | `window_close_lag_seconds > 120` | P2 | #telemetry-delay |
| A7 | Drift open > 2 h | P2 | #drift |
| A8 | DB pool > 90 % for 2 min | P2 | #database-pressure |
| A9 | Redis fallback active > 5 min | P3 | #redis-degraded |
| A10 | Dead letter created | P2 | #dead-letter |
| A11 | 5xx rate > 5 % / 5 min | P1 | #service-down |
| A12 | Approval expiry sweep missed 3 cycles | P2 | #worker-stalled |

## Routing

| Severity | Channel | Ack |
| --- | --- | --- |
| P1 | email + push | required within 15 min, else repeat |
| P2 | email | best effort |
| P3 | email digest | none |

## Alert content requirements

Every alert includes: check name, current value, threshold, service, environment, last good timestamp, runbook link, and the correlation/trace id when applicable.

## Anti-noise rules

- No alert without a runbook.
- No alert on a metric that also alerts at the HTTP monitor layer (dedupe by check id).
- Alerts auto-resolve when the condition clears, with a recovery notification.
- Flapping guard: an alert that fires and resolves 3× in an hour triggers a single "flapping" summary.

## Product-facing notifications (distinct)

Approval requests, pauses, incidents and completions are **product** emails via Resend ([resend-integration](../07-integrations/resend-integration.md)). They are not operational alerts and must not be routed to the on-call channel.

## Testing

Each alert has a drill documented and at least one executed in staging before launch.

## Dependencies

[service-metrics](service-metrics.md).

## Acceptance criteria

- Every alert has a runbook anchor that exists.
- Drills recorded with detection time.
- No hidden alert paths (all defined here).

## Related documents

- [incident-response](incident-response.md)
