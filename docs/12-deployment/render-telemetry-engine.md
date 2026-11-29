# Render: telemetry-engine

## Purpose

Configuration for the ingest and aggregation service.

## Scope

One Render web service.

## Settings

| Setting | Value |
| --- | --- |
| Type | Web Service (Docker) |
| Dockerfile | `services/telemetry-engine/Dockerfile` |
| Port | `8082` |
| Health check | `/health/ready` |
| Domain | `telemetry.releasemind.app` |
| Public | yes (customer SDKs send events) |

## Required env

`DATABASE_URL` (pooled), `DATABASE_DIRECT_URL`, `REDIS_URL`, `INTERNAL_SERVICE_SECRET`, `TELEMETRY_MAX_BATCH_EVENTS=500`, `TELEMETRY_RETENTION_DAYS=30`, `APP_ENV`, `RUST_LOG`, OTLP vars.

## Exposure considerations

Accepting unauthenticated-looking traffic is not acceptable; every request needs an API key. Additional controls:

- API key hashed lookup with a constant-time comparison.
- Rate limits per key (600/min) enforced in Redis.
- Body and event size caps.
- No read endpoints for raw events (only aggregates), limiting exfiltration value.
- CORS allows all origins (SDKs call from browsers) **without** credentials, which is safe because auth is a header key, not a cookie.

## Window closer

The closer runs inside this service under a leader lock. It must not be split into a separate worker in v1: the closer and ingest share the same table and connection pool, and keeping them together avoids a second coordination surface.

## Scaling note

Ingest is stateless except for the closer leader. Multiple instances are safe; the advisory lock ensures one closer.

## Verification

```bash
curl -s https://telemetry.releasemind.app/health/ready
curl -s -X POST https://telemetry.releasemind.app/api/v1/telemetry/events -d '{}' -H 'content-type: application/json'
# 401 expected
```

## Acceptance criteria

- Unauthenticated ingest rejected.
- Window close lag monitored.
- Rate limits enforced.

## Related documents

- [telemetry-ingestion](../09-observability/telemetry-ingestion.md)
- [telemetry-api](../05-api/telemetry-api.md)
