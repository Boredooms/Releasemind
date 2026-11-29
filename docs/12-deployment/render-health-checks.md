# Render Health Checks

## Purpose

Define the endpoints Render polls and what they must (and must not) do.

## Scope

Web services: control-plane, ingress, telemetry-engine.

## Endpoints

| Path | Checks | Timeout | Used by |
| --- | --- | --- | --- |
| `/health/live` | process alive | 1 s | internal |
| `/health/ready` | DB reachable, migrations current, Redis optional | 3 s | Render health check |
| `/health/deep` | + provider reachability, outbox freshness | 10 s | external monitor only |
| `/api/v1/system-status` | aggregate for the UI | 3 s | frontend |

## Rules

1. `/health/live` must not touch any dependency — a dependency outage must not trigger a restart loop.
2. `/health/ready` fails when the DB is unreachable or migrations are behind: the service cannot serve correctly.
3. Redis failure marks `degraded` but keeps `ready` true (rate limiting falls back).
4. `/health/deep` is never used by Render: it is slow and would cause spurious restarts.
5. No health response includes versions, env values, connection strings or stack traces.
6. Health endpoints are unauthenticated and rate-limited by IP to prevent abuse.

## Response shape

```json
{ "status": "ready", "checks": { "database": "ok", "redis": "degraded", "migrations": "ok" }, "uptime_seconds": 4123 }
```

`status` ∈ `ready | degraded | not_ready`. HTTP 200 for `ready`/`degraded`, 503 for `not_ready`.

## Render configuration

| Service | Path | Grace period |
| --- | --- | --- |
| control-plane | `/health/ready` | 60 s (cold start tolerance) |
| integration-ingress | `/health/ready` | 60 s |
| telemetry-engine | `/health/ready` | 60 s |

## Cold starts

Free-tier services sleep. The first request after sleep may take 30–60 s; Render's grace period must exceed that, and the frontend must retry rather than show a hard error.

## Testing

- DB stopped → `not_ready`, 503.
- Redis stopped → `degraded`, 200.
- Migration pending → `not_ready`.
- Response contains no secret-shaped field.

## Acceptance criteria

- Render polls only `/health/ready`.
- Live never depends on external services.
- Degraded vs not-ready distinction implemented.

## Related documents

- [health-checks](../03-backend/health-checks.md)
- [uptime-monitoring](../09-observability/uptime-monitoring.md)
