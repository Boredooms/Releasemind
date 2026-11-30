# ADR-029: One image on Render's free plan, every process a web service, session pooler at runtime

## Status
Accepted — 2026-11-30. Amends [ADR-012](adr-012-render-backend-deployment.md) (service types) and answers Q-03 in [open-questions](../15-implementation/open-questions.md).

## Context
The Render workspace is on the free plan, which offers web services only: background workers and private services need a paid instance type. [render-backend-deployment](../12-deployment/render-backend-deployment.md) planned two background workers and a Dockerfile per service. During the first deploy, every service's readiness probe failed intermittently with `unnamed prepared statement does not exist` against the Supabase transaction pooler (port 6543), even with the statement cache disabled: sqlx sends Parse and Bind in separate round trips and the pooler may route them to different backends.

## Decision
1. One multi-stage `Dockerfile` at the repository root compiles the workspace once and ships `control-plane`, `release-orchestrator`, `telemetry-engine`, `maintenance-worker` and `migrate`. Each Render service selects its binary with its Docker command (`render.yaml`).
2. All four services are free-plan web services in `singapore`, each with health check `/health/ready`. Only `releasemind-api` (control-plane) and `releasemind-telemetry` (ingest) take product traffic; the orchestrator and maintenance worker expose health endpoints only.
3. The GitHub webhook receiver stays the separate `releasemind-ingress` service ([ADR-025](adr-025-integration-ingress-placement.md)). The workspace's `services/integration-ingress` crate is not deployed.
4. Deployed services set `DATABASE_URL` to the Supabase **session** pooler (port 5432). Pools are sized so the four services together hold at most 13 connections: control-plane 5, telemetry-engine 3, orchestrator 3, maintenance 2. The transaction pooler remains acceptable for local runs and tests.
5. Free services sleep after about 15 minutes without inbound traffic. Each service reads `PEER_WAKE_URLS` (the other three services' `/health/live`) and pings them once a minute for 15 minutes after it starts and for as long as the backend has work: an active release (running, awaiting approval or paused) or undispatched outbox rows. A user request or an SDK batch wakes one service; it wakes the rest. With no work, all four sleep, which keeps instance hours proportional to use.
6. Migrations are not run on deploy. `migrate --check` is a read-only comparison of `_sqlx_migrations` with the embedded set; `migrate` runs only when the check reports pending migrations.

## Rationale
- One build artefact guarantees every service runs the same commit.
- Web services with health checks give each process a public readiness signal, which background workers cannot.
- Session pooling removes the prepared-statement failure without changing query code.

## Consequences
| Positive | Negative |
| --- | --- |
| No paid plan needed to run the full backend | Free web services sleep after inactivity; the orchestrator and maintenance loops pause until the next request wakes them |
| Readiness is provable from the public internet for every process | Four builds of the same Dockerfile per commit (one per service) |
| No prepared-statement errors at runtime | Session pooling caps concurrent connections; pool sizes must stay within the pooler's session limit |

Rejected: background workers (not available on the free plan); one container running all processes (one failing process would be masked by the others' health); keeping the transaction pooler with retries (hides a protocol mismatch instead of removing it).

Repayment trigger: moving to a paid instance type converts the orchestrator and maintenance worker to background workers with heartbeat-only liveness, as ADR-012 planned (TD-16).

## Related
- [ADR-012](adr-012-render-backend-deployment.md)
- [ADR-025](adr-025-integration-ingress-placement.md)
- [render-backend-deployment](../12-deployment/render-backend-deployment.md)
- [supabase-connection-pooling](../12-deployment/supabase-connection-pooling.md)
