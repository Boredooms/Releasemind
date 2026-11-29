# Render Backend Deployment

## Purpose

Deploy the five Rust services to Render with correct types, builds and networking.

## Scope

Service creation and shared configuration. Per-service detail in the sibling documents.

## Service types

| Service | Render type | Port | Health path |
| --- | --- | --- | --- |
| control-plane | Web Service | 8080 | `/health/ready` |
| integration-ingress | Web Service | 8081 | `/health/ready` |
| telemetry-engine | Web Service | 8082 | `/health/ready` |
| release-orchestrator | Background Worker | — | heartbeat |
| maintenance-worker | Background Worker | — | heartbeat |

Workers expose no HTTP port; Render's worker type has no health check, so liveness is proven by heartbeats to Better Stack and by metric absence alerts.

## Steps

1. Create a Render Blueprint (or individual services) from the repository.
2. Language: **Docker**; Dockerfile per service (`services/<name>/Dockerfile`) with the repo root as build context.
3. Set the environment (staging/production) and the branch (`main`).
4. Add environment variables per service ([render-environment-variables](render-environment-variables.md)).
5. Set the health check path (web services only) and the instance type.
6. Attach custom domains for public services (`api.`, `ingress.`, `telemetry.`).
7. Deploy; watch build logs for the Rust build (cold build 8–12 min).
8. Verify `/health/ready` and `/health/deep` on the public URL.

## Render Blueprint sketch

```yaml
services:
  - type: web
    name: releasemind-control-plane-prod
    runtime: docker
    dockerfilePath: ./services/control-plane/Dockerfile
    dockerContext: .
    healthCheckPath: /health/ready
    envVars:
      - key: APP_ENV
        value: production
      - key: DATABASE_URL
        sync: false
```

`sync: false` marks secrets as dashboard-managed, so the blueprint never contains values.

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
| Build OOM | building the whole workspace without `-p`; limit to the service |
| Port mismatch | `BIND_ADDR` not matching Render's detected port |
| Health check failing | DB unreachable (wrong pooler URL) or migrations not applied |
| Worker exits immediately | missing `REDIS_URL` or invalid `APP_ENV` |

## Acceptance criteria

- All five services deploy from the same commit.
- Health checks configured for web services.
- Secrets dashboard-managed.

## Related documents

- [render-environment-variables](render-environment-variables.md)
- [ADR-012](../adr/adr-012-render-backend-deployment.md)
