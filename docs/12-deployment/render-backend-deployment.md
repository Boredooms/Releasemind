# Render Backend Deployment

## Purpose

Deploy the five Rust services to Render with correct types, builds and networking.

## Scope

Service creation and shared configuration. Per-service detail in the sibling documents.

## Service types

As deployed ([ADR-029](../adr/adr-029-render-free-plan-topology.md)): the workspace is on Render's free plan, which has no background workers or private services, so every process is a web service built from the root `Dockerfile` and described in the root `render.yaml`.

| Render service | Binary (Docker command) | Public URL | Health path | Role |
| --- | --- | --- | --- | --- |
| `releasemind-api` | `control-plane` | `https://releasemind-api.onrender.com` | `/health/ready` | product API for the web app |
| `releasemind-telemetry` | `telemetry-engine` | `https://releasemind-telemetry.onrender.com` | `/health/ready` | telemetry ingest (`/api/v1/telemetry/*`) and window closing |
| `releasemind-orchestrator` | `release-orchestrator` | `https://releasemind-orchestrator.onrender.com` | `/health/ready` | outbox relay, stage advance and rollback against Flagsmith |
| `releasemind-maintenance` | `maintenance-worker` | `https://releasemind-maintenance.onrender.com` | `/health/ready` | maintenance jobs and approval emails |
| `releasemind-ingress` | separate repository ([ADR-025](../adr/adr-025-integration-ingress-placement.md)) | `https://releasemind-ingress.onrender.com` | `/health/ready` | GitHub webhook receiver |

Render injects `PORT` (10000); each service binds to it when its `*_BIND` variable is unset. The orchestrator and maintenance worker also send Better Stack heartbeats. Free services sleep when idle (TD-16).

## Steps

1. Push to `main`; each service auto-deploys from the same commit with the root `Dockerfile` (build context `.`).
2. Set per-service variables from [render-environment-variables](render-environment-variables.md) with the Render API or dashboard; `render.yaml` marks every secret `sync: false`.
3. Check the hosted database read-only with `migrate --check`; run `migrate` only if it reports pending migrations.
4. Verify `/health/ready` returns 200 with `"database":"ok"` on every public URL.

## Render Blueprint

The authoritative blueprint is `render.yaml` at the repository root (validated with `render blueprints validate`). `sync: false` marks secrets as dashboard-managed, so the blueprint never contains values.
## Networking

- Public web services are reachable on their Render URL and custom domains.
- Service-to-service calls use the public HTTPS URL plus the internal HMAC header, because workers cannot reach private services on the free tier without a private network configuration.
- Database access is direct via Supabase (TLS), not through a proxy.

## Deploy policy

- Auto-deploy on green `main` builds.
- Manual deploy button available for rollback to a previous image digest.
- Never deploy from a branch other than `main` to production.

## Common failures

| Symptom | Cause |
| --- | --- |
| Build OOM | building test targets in the image; the Dockerfile builds only the service binaries |
| Port mismatch | `BIND_ADDR` not matching Render's detected port |
| Health check failing | DB unreachable, transaction pooler URL (`unnamed prepared statement does not exist`), or migrations not applied |
| Worker exits immediately | missing `REDIS_URL` or invalid `APP_ENV` |

## Acceptance criteria

- All four Render services from this repository deploy from the same commit.
- Health checks configured for web services.
- Secrets dashboard-managed.

## Related documents

- [render-environment-variables](render-environment-variables.md)
- [ADR-012](../adr/adr-012-render-backend-deployment.md)
