# Health API

## Purpose

Specify the unauthenticated health endpoints and the authenticated system-status endpoint used by the UI.

## Scope

`/health/*` and `/api/v1/system-status`. Semantics in [health-checks](../03-backend/health-checks.md).

## GET /health/live

No auth. Response `200`:

```json
{ "status": "ok", "service": "control-plane", "version": "0.1.0", "commit": "abc1234", "app_env": "production" }
```

Never touches dependencies. p99 < 5 ms.

## GET /health/ready

No auth. `200` when required dependencies pass, `503` otherwise.

```json
{ "status": "ready",
  "checks": {
    "db": { "ok": true, "latency_ms": 3 },
    "schema": { "ok": true, "version": 27 },
    "redis": { "ok": true, "degraded": false },
    "jwks": { "ok": true, "cached_at": "2026-11-29T11:00:00Z" },
    "outbox_consumer": { "ok": true, "lag_seconds": 2 }
  } }
```

Not-ready example:

```json
{ "status": "not_ready", "checks": { "db": { "ok": false, "error": "timeout" } } }
```

Notes:

- `redis` failure sets `degraded: true` but does **not** make readiness fail.
- `flagsmith` is never checked (an external outage must not remove capacity).
- Cached 2 s.

## GET /health/deep

Internal only, HMAC-signed. Performs a read per dependency plus a Flagsmith read of a probe project. Returns `200` only when all pass, with latencies. Rate 6/min.

```json
{ "status": "ok", "checks": { "db": 3, "redis": 1, "flagsmith": 128, "clerk_jwks": 12 }, "checked_at": "…" }
```

Used by Better Stack; **not** by the platform load balancer.

## GET /api/v1/system-status

Authenticated. Aggregates the services' readiness for the UI status dot:

```json
{ "services": [
  { "name": "control-plane", "status": "ready" },
  { "name": "telemetry-engine", "status": "degraded", "note": "redis" },
  { "name": "release-orchestrator", "status": "ready" }
], "overall": "degraded", "checked_at": "…" }
```

`overall`: `ok` | `degraded` | `down` | `unknown`. Cached 30 s. Served from the control plane querying internal health over HMAC with 2 s timeouts; a failed probe yields `unknown`, not `down`.

## Interpretation contract for clients

| Field | Meaning |
| --- | --- |
| `status` | process-level liveness/readiness only |
| `degraded` | platform works with reduced capability |
| `unknown` | could not determine (never shown as healthy) |

## Acceptance criteria

- Live endpoint has no dependency calls (test asserts no DB connection acquired).
- Readiness flips to 503 within 100 ms of DB failure.
- Deep endpoint requires HMAC.

## Related documents

- [uptime-monitoring](../09-observability/uptime-monitoring.md)
- [render-health-checks](../12-deployment/render-health-checks.md)
