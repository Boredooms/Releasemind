# Better Stack Integration

## Purpose

Define how Better Stack provides uptime monitoring, log aggregation and alert delivery.

## Scope

Operational monitoring. Instrumentation in [opentelemetry-integration](opentelemetry-integration.md).

## What is used

| Capability | Use |
| --- | --- |
| Uptime monitors | HTTP checks per service + one browser check for the SPA |
| Heartbeat monitors | orchestrator and maintenance worker liveness via a pulse endpoint or scheduled job |
| Log aggregation | ingestion of stdout JSON from Render |
| Alerts | email (and optionally Slack webhook, roadmap) to the on-call owner |
| Status page (optional) | public status if enabled |

> **UNVERIFIED:** monitor count, retention and alert-channel allowances are plan-specific. Confirm at <https://betterstack.com/docs>. Plan for 10 monitors (5 health + 1 deep + 1 frontend + heartbeats).

## Monitors

| Monitor | URL | Interval | Expected |
| --- | --- | --- | --- |
| control-plane health | `https://api.releasemind.app/health/ready` | 60 s | 200 |
| ingress health | `https://ingest.releasemind.app/health/ready` | 60 s | 200 |
| telemetry health | `https://telemetry.releasemind.app/health/ready` | 60 s | 200 |
| deep health | `https://api.releasemind.app/health/deep` (HMAC via header) | 300 s | 200 |
| frontend | `https://releasemind.app/login` (browser check) | 300 s | 200 + title match |
| orchestrator pulse | heartbeat pushed every 60 s by the orchestrator | 60 s | heartbeat received |
| maintenance pulse | heartbeat every 60 s | 60 s | heartbeat received |

Heartbeat design: the worker issues an HTTP GET to a Better Stack heartbeat URL every minute; missing beats trigger an alert. This detects "process running but loop stuck", which a port check cannot.

## Alert routing

| Severity | Condition | Channel | Escalation |
| --- | --- | --- | --- |
| P1 | 2 consecutive ready failures on control-plane | email + push | 15 min no-ack → repeat |
| P1 | heartbeat missing 3× | email | same |
| P2 | deep health failing (provider dependency) | email | none |
| P3 | frontend check failing | email | none |

Alerts include the failing check name and last successful time. Runbooks referenced from alert descriptions ([failure-runbooks](../14-operations/failure-runbooks.md)).

## Log ingestion

- Render forwards service stdout to Better Stack (or a shipper collects it), JSON parsed so `level`, `service`, `trace_id` become queryable.
- Retention: plan-dependent (typically days). Long-term retention is **not** relied upon; audit data lives in PostgreSQL.
- PII rule: logs never contain emails or tokens; a query for `@` in message fields should return only legitimate addresses in admin-action logs (reviewed monthly).

## What Better Stack does not replace

- Release evidence (PostgreSQL + telemetry windows).
- Audit trail.
- Long-term metric history.

## Setup steps (summary)

1. Create the team and a "ReleaseMind" source.
2. Add HTTP monitors with the intervals above and expected status codes.
3. Add a browser check for the login page with a content assertion.
4. Create heartbeat monitors and copy the URLs into `BETTERSTACK_HEARTBEAT_ORCHESTRATOR` / `..._MAINTENANCE` env vars.
5. Configure the escalation policy and email recipients.
6. Optionally add a Slack integration for the on-call channel.
7. Verify each monitor by pausing a service in staging and confirming alert receipt.

## Secrets

The heartbeat URL is a secret capability (anyone can fake a beat). Stored in env, rotated by regenerating the heartbeat in Better Stack.

## Testing

- Alert drill quarterly: stop a staging service, confirm alert within 3 minutes, record time to detect.
- Heartbeat test: stop the job loop while keeping the process alive, confirm alert.

## Dependencies

[health-checks](../03-backend/health-checks.md).

## Acceptance criteria

- Every deployed service has an uptime monitor.
- Workers have heartbeats, not just ports.
- Alert drill performed before launch.

## Related documents

- [uptime-monitoring](../09-observability/uptime-monitoring.md)
- [alerting](../09-observability/alerting.md)
