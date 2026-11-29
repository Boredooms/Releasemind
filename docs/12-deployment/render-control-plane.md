# Render: control-plane

## Purpose

Configuration specific to the control-plane web service.

## Scope

One Render web service.

## Settings

| Setting | Value |
| --- | --- |
| Type | Web Service (Docker) |
| Dockerfile | `services/control-plane/Dockerfile` |
| Context | repository root |
| Build | `cargo build --release --locked -p control-plane` |
| Start | `./target/release/control-plane` |
| Port | `8080` (`BIND_ADDR=0.0.0.0:8080`) |
| Health check | `/health/ready` |
| Instances | 1 (free/starter tier) |
| Autoscaling | configured, disabled |
| Domain | `api.releasemind.app` |

## Required env

`DATABASE_URL`, `DATABASE_DIRECT_URL`, `REDIS_URL`, `CLERK_ISSUER`, `CLERK_JWKS_URL`, `INTERNAL_SERVICE_SECRET`, `ENCRYPTION_KEY`, `APP_BASE_URL`, `APP_ENV=production`, `RUST_LOG=info`, `OTEL_EXPORTER_OTLP_ENDPOINT`, `OTEL_SERVICE_NAME=control-plane`.

## Behaviour notes

- Serves user-facing REST, approvals, audit, settings.
- Holds the outbox relay for user-initiated provider commands (single leader via advisory lock).
- Owns the meeting point for Clerk JWKS caching; a cold start refetch is expected and must not fail requests (serves from cache, refreshes in background).
- Cold starts on free tier: the frontend must show a reconnecting banner and retry `/health/ready` rather than erroring permanently.

## Verification

```bash
curl -s https://api.releasemind.app/health/ready
curl -s https://api.releasemind.app/api/v1/system-status
```

## Rollback

Redeploy the previous image digest from Render's deploy history ([deployment-rollback](deployment-rollback.md)).

## Acceptance criteria

- Health check green after deploy.
- Approvals and releases work against production DB.
- No secret in build logs.

## Related documents

- [render-backend-deployment](render-backend-deployment.md)
