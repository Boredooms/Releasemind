# Uptime Monitoring

## Purpose

Define external checks that detect unavailability and functional failure.

## Scope

Monitoring configuration. Provider steps in [better-stack-integration](../07-integrations/better-stack-integration.md).

## Checks

| Check | Target | Interval | Pass |
| --- | --- | --- | --- |
| API ready | `/health/ready` | 60 s | 200 + `status: ready` |
| Ingress ready | `/health/ready` | 60 s | 200 |
| Telemetry ready | `/health/ready` | 60 s | 200 |
| Deep health | `/health/deep` | 300 s | 200 |
| Frontend | `/login` | 300 s | 200 + title |
| Orchestrator heartbeat | Better Stack heartbeat | 60 s | beat received |
| Maintenance heartbeat | heartbeat | 60 s | beat received |

## Why separate functional checks

`/health/ready` proves dependencies; the **deep** check proves the platform can actually talk to Flagsmith and read a probe project. A release product that cannot reach its provider is not healthy, even if all ports answer.

## Alert thresholds

| Condition | Severity | Action |
| --- | --- | --- |
| 2 consecutive ready failures (one region) | P1 | page |
| any deep failure for 3 consecutive checks | P2 | notify |
| heartbeat missed 3× | P1 | page |
| frontend check failing | P3 | notify |

## Status semantics in the UI

`/api/v1/system-status` aggregates readiness for the status dot: `ok`, `degraded`, `down`, `unknown`. `unknown` (probe failed) is never displayed as healthy.

## Maintenance windows

Scheduled work (migrations) pauses monitors for the window; the window is announced in the ops channel and recorded in [production-maintenance](../14-operations/production-maintenance.md).

## Testing

- Drill: stop staging control-plane → alert within 3 min.
- Drill: block provider access → deep check fails, alerts.
- Verify alerts include runbook link.

## Dependencies

[health-checks](../03-backend/health-checks.md).

## Acceptance criteria

- Every service monitored externally.
- Workers use heartbeats.
- Drills recorded with measured detection time.

## Related documents

- [alerting](alerting.md)
