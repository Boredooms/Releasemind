# Container Architecture

## Purpose

Define each deployable container: image, ports, resources, scaling, health, dependencies and startup order.

## Scope

Deployment-facing container specification. Docker details in [docker-architecture](../12-deployment/docker-architecture.md).

## Container matrix

| Container | Binary | Port | Kind | Min instances | Scale trigger |
| --- | --- | --- | --- | --- | --- |
| `web` | static bundle | 443 (Vercel) | SPA | n/a | n/a |
| `control-plane` | `control-plane` | 8080 | web | 1 | CPU > 70 % or rps > 50 |
| `integration-ingress` | `integration-ingress` | 8081 | web | 1 | webhook rps |
| `telemetry-engine` | `telemetry-engine` | 8082 | web | 1 | ingest rps / p95 |
| `release-orchestrator` | `release-orchestrator` | 8083 (health only) | worker + health | 1 | outbox lag > 30 s |
| `maintenance-worker` | `maintenance-worker` | 8084 (health only) | worker | 1 | job backlog |

Workers expose an HTTP health listener because Render requires a port for health checks on web services; as background workers they still bind a loopback port for liveness.

## Per-container specification

### control-plane

- Env: `DATABASE_URL`, `REDIS_URL`, `CLERK_*`, `ENCRYPTION_KEY`, `INTERNAL_SERVICE_SECRET`, `RESEND_API_KEY`, `FLAGSMITH_API_URL`, `OTEL_*`.
- Depends on: PostgreSQL (required), Redis (optional, degraded mode), Clerk JWKS (required for auth).
- Readiness: DB `SELECT 1` + JWKS cached (or fetchable).
- Startup: connect pool (min 2, max 10) → run migration check (read-only assertion that schema version ≥ expected) → bind.

### integration-ingress

- Env: adds `GITHUB_APP_ID`, `GITHUB_PRIVATE_KEY`, `GITHUB_WEBHOOK_SECRET`.
- Readiness: DB + private key parses.
- Must reject unsigned requests before any DB read.

### telemetry-engine

- Env: DB, Redis, `TELEMETRY_MAX_BATCH` (default 500), `TELEMETRY_MAX_EVENT_BYTES` (8192).
- Readiness: DB + Redis (Redis optional: if down, rate limiting falls back to in-process token bucket and readiness stays ready with `degraded: true`).
- Window worker runs inside the same process with a leader lock.

### release-orchestrator

- Env: DB, Redis (locks), `FLAGSMITH_*`, `OTEL_*`.
- Single-writer per release enforced by advisory lock `pg_try_advisory_lock(hash(release_id))`.
- Readiness: DB reachable and outbox consumer started.

### maintenance-worker

- Env: DB, Redis, `RESEND_API_KEY`, `APP_BASE_URL`.
- Job types: outbox relay fallback, email send, approval expiry sweep, drift reconcile, job retry.
- Leader election: Redis lock `rm:leader:maintenance` TTL 30 s renewed every 10 s; DB advisory lock as fallback when Redis down.

## Resource sizing (demo)

| Container | vCPU | RAM | Notes |
| --- | --- | --- | --- |
| control-plane | 0.5 | 512 MB | Rust binary ~15 MB RSS baseline |
| integration-ingress | 0.25 | 256 MB | bursty |
| telemetry-engine | 0.5 | 512 MB | aggregation memory per batch capped |
| release-orchestrator | 0.5 | 512 MB | long-lived |
| maintenance-worker | 0.25 | 256 MB | idle-mostly |

## Startup and dependency ordering

```mermaid
flowchart LR
  PG[(PostgreSQL)] --> CP
  PG --> IN
  PG --> TE
  PG --> ORC
  PG --> MW
  RD[(Redis)] -.optional.-> CP
  CL[Clerk JWKS] --> CP
  FS[Flagsmith] --> ORC
  GH[GitHub] --> IN
```

No container requires another ReleaseMind container to start. All coordination is through PostgreSQL. This is deliberate: it makes independent deploys and restarts safe.

## Port and binding rules

- Bind `0.0.0.0:$PORT` in containers (Render requires it); local development uses `127.0.0.1`.
- Health endpoints are unauthenticated and must not touch external providers.
- Metrics endpoint `/metrics` is not exposed publicly in production; OTel push is used instead.

## Dependencies

[deployment-topology](deployment-topology.md), [render-backend-deployment](../12-deployment/render-backend-deployment.md).

## Acceptance criteria

- Each container starts with only its documented env set.
- Every container answers `/health/live` within 5 s of bind.
- No container requires a peer ReleaseMind container to become ready.

## Related documents

- [system-overview](system-overview.md)
- [component-architecture](component-architecture.md)
- [health-checks](../03-backend/health-checks.md)
