# Health Checks

## Purpose

Define liveness and readiness semantics precisely enough that platform health checks, uptime monitors and load balancers behave correctly.

## Scope

`/health/live`, `/health/ready` for every service, plus the deep synthetic probe used by Better Stack.

## Endpoints

### `GET /health/live`

- Returns `200 {"status":"ok","service":"control-plane","version":"0.1.0"}`.
- Must not touch DB, Redis or providers.
- Purpose: process is alive and serving HTTP.

### `GET /health/ready`

- `200 {"status":"ready","checks":{...}}` when all required dependencies pass.
- `503 {"status":"not_ready","checks":{...}}` otherwise.
- Cached for 2 s to avoid probe storms.

| Check | Required | Timeout | Failure |
| --- | --- | --- | --- |
| `db` | yes | 1 s (`SELECT 1`) | 503 |
| `schema` | yes | boot-time only | 503 until matched |
| `redis` | no (degrades) | 500 ms | `degraded: true`, still 200 |
| `jwks` | yes for control-plane | 2 s cached | 503 if cache stale > 5 min |
| `outbox_consumer` | yes for orchestrator | — | 503 if loop stalled > 90 s |
| `flagsmith` | no | not called | reported as `unknown` |

Readiness never calls Flagsmith or GitHub: an external provider outage must not remove all instances from rotation, because the platform still serves reads and approvals.

### `GET /health/deep`

- Internal only (HMAC), used by the synthetic monitor.
- Performs one read per dependency plus a Flagsmith read of a designated probe project.
- Returns 200 only if all pass; includes latencies.
- Not used by the platform load balancer; rate limited to 6/min.

## Version and build metadata

```json
{ "version": "0.1.0", "commit": "abc1234", "built_at": "2026-11-28T10:00:00Z", "app_env": "production" }
```

Exposed on `/health/live` so a deploy verification can confirm the running commit.

## Platform configuration

| Platform | Use |
| --- | --- |
| Render | `healthCheckPath: /health/ready` for web services |
| Render workers | process-based; readiness is informational |
| Better Stack | `/health/deep` every 60 s per service + one browser check for the SPA |

## Failure interpretation

| Symptom | Meaning |
| --- | --- |
| Live fails | process dead or port closed |
| Ready fails with `db` false | database unreachable or pool exhausted |
| Ready true, actions failing | authorisation or provider problem, not process health |
| Ready flapping | DB latency near timeout — investigate pool size |

## Anti-patterns

- Do not include business checks (e.g. "can Flagsmith be reached") in readiness.
- Do not return 200 with `"status":"down"`.
- Do not make readiness expensive; it is called frequently.

## Dependencies

[container-architecture](../02-architecture/container-architecture.md).

## Acceptance criteria

- Readiness returns 503 within 100 ms of DB failure in tests.
- `/health/live` p99 < 5 ms.
- Uptime monitor uses `/health/deep` and alerts on 2 consecutive failures.

## Related documents

- [uptime-monitoring](../09-observability/uptime-monitoring.md)
- [render-health-checks](../12-deployment/render-health-checks.md)
- [health-api](../05-api/health-api.md)
