# Render Environment Variables

## Purpose

Single reference for every backend variable: name, consumers, requiredness and source.

## Scope

Staging and production (values never documented here).

## Core

| Variable | Consumers | Required | Source |
| --- | --- | --- | --- |
| `APP_ENV` | all | yes | manual: `staging`/`production` |
| `LOG_LEVEL` | all | no (`info`) | manual |
| `RUST_LOG` | all | no | `info,sqlx=warn` |
| `APP_BASE_URL` | control-plane, maintenance | yes | frontend URL |
| `INTERNAL_SERVICE_SECRET` | all | yes | generated (32+ bytes) |
| `ENCRYPTION_KEY` | control-plane, orchestrator | yes | generated (base64 32 bytes) |
| `DATABASE_URL` | all | yes | Supabase session pooler, port 5432 ([ADR-029](../adr/adr-029-render-free-plan-topology.md)) |
| `DATABASE_DIRECT_URL` | migrations (`migrate`, `migrate --check`) | yes | Supabase session pooler or direct connection, port 5432 |
| `REDIS_URL` | all | yes | Upstash TLS URL |
| `OTEL_EXPORTER_OTLP_ENDPOINT` | all | no | Better Stack OTLP endpoint |
| `OTEL_SERVICE_NAME` | all | no | per service |
| `OTEL_SAMPLING_RATIO` | all | no (`0.1`) | manual |

## Auth

| Variable | Consumers | Required |
| --- | --- | --- |
| `CLERK_ISSUER` | control-plane | yes |
| `CLERK_JWKS_URL` | control-plane | yes |
| `CLERK_SECRET_KEY` | control-plane (admin ops only) | optional |
| `CLERK_WEBHOOK_SECRET` | control-plane (user sync) | optional (roadmap) |

## Integrations

| Variable | Consumers | Required |
| --- | --- | --- |
| `FLAGSMITH_API_URL` | orchestrator | yes (default `https://api.flagsmith.com`) |
| `FLAGSMITH_EDGE_URL` | orchestrator | yes (default `https://edge.api.flagsmith.com`) |
| `FLAGSMITH_ORGANIZATION_TOKEN` | orchestrator | yes (demo project) |
| `TELEMETRY_IDENTITY_SALT` | telemetry-engine | yes (32+ random chars; pepper for identity hashes) |
| `TELEMETRY_BIND` | telemetry-engine | no (default `0.0.0.0:8083`, or `PORT`) |
| `FLAGSMITH_ENVIRONMENT_KEY` | orchestrator | no (client-side evaluation key) |
| `ENCRYPTION_KEY_VERSION` | control-plane, orchestrator | no (default `1`) |
| `CONTROL_PLANE_BIND` | control-plane | no (default `0.0.0.0:8080`, or `PORT`) |
| `CLERK_ALLOWED_ORIGINS` | control-plane | no (comma-separated; defaults to local dev origins plus `APP_BASE_URL`) |
| `GITHUB_CLIENT_ID` | ingress | no (App client id; the App id is used for tokens) |
| `BETTERSTACK_INGESTING_HOST` | all | no (source ingest host) |
| `GITHUB_APP_ID` | ingress | yes |
| `GITHUB_PRIVATE_KEY` | ingress | yes (PEM, newlines literal) |
| `GITHUB_WEBHOOK_SECRET` | ingress | yes |
| `RESEND_API_KEY` | control-plane, maintenance | yes |
| `EMAIL_FROM` | same | yes (`ReleaseMind <notifications@releasemind.app>`) |

## Observability / workers

| Variable | Consumers |
| --- | --- |
| `BETTERSTACK_SOURCE_TOKEN` | all |
| `BETTERSTACK_HEARTBEAT_ORCHESTRATOR_URL` | orchestrator |
| `BETTERSTACK_HEARTBEAT_MAINTENANCE_URL` | maintenance |
| `PEER_WAKE_URLS` | all four Render services: comma-separated `/health/live` URLs of the other three; unset disables peer wake-up ([ADR-029](../adr/adr-029-render-free-plan-topology.md)) |

## Telemetry engine

| Variable | Default |
| --- | --- |
| `TELEMETRY_MAX_BATCH_EVENTS` | 500 |
| `TELEMETRY_RETENTION_DAYS` | 30 |
| `TELEMETRY_INGEST_RATE_LIMIT` | 600/min |

## Rules

1. Never commit values; this table lists names only.
2. A multi-line PEM must be set with literal `\n` or via Render's file-secret field — a PEM with real newlines pasted into a single-line field breaks JWT signing.
3. Secrets are per environment.
4. Adding a variable requires updating this table in the same PR.

## Acceptance criteria

- Every variable read by code appears here.
- No value in the repository.
- PEM handling documented and verified once in staging.

## Related documents

- [secret-management](../10-security/secret-management.md)
- [configuration-management](../03-backend/configuration-management.md)
