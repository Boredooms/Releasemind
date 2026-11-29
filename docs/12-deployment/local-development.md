# Local Development

## Purpose

Define what a developer needs to run the whole system locally.

## Scope

Setup steps and expectations.

## Prerequisites

| Tool | Version |
| --- | --- |
| Rust | stable (2024 edition), `rustup` |
| Node | 20 LTS |
| Bun | 1.x |
| Docker Desktop | current (for Postgres/Redis) |
| `sqlx-cli` | matching SQLx version |
| `cargo-watch`, `cargo-nextest` | optional but recommended |

## Steps

1. Start infrastructure: `docker compose up -d postgres redis` ([docker-compose](docker-compose.md)).
2. Configure: copy `.env.example` to `.env`, fill local values (mock provider base URL, local DB URL).
3. Migrate: `sqlx database create && sqlx migrate run`.
4. Start backend: `cargo run -p control-plane`, then `cargo run -p integration-ingress`, `cargo run -p telemetry-engine`, `cargo run -p release-orchestrator`, `cargo run -p maintenance-worker`.
5. Start provider mock: `cargo run -p flagsmith-mock` (port 8090).
6. Start frontend: `cd apps/web && bun install && bun run dev`.
7. Open `http://127.0.0.1:5173`.

## Ports

| Service | Port |
| --- | --- |
| Frontend | 5173 |
| control-plane | 8080 |
| integration-ingress | 8081 |
| telemetry-engine | 8082 |
| orchestrator | none (worker) |
| maintenance | none (worker) |
| Postgres | 5432 |
| Redis | 6379 |
| Flagsmith mock | 8090 |

## Local auth

Two options: (a) Clerk development instance with real sign-in, (b) `AUTH_MODE=local` which accepts a signed test JWT minted by a local helper. Option (b) is for tests; day-to-day development should use (a) so the real flow is exercised.

## Common problems

| Symptom | Cause |
| --- | --- |
| `DATABASE_URL` refused | Postgres container not up, or wrong port |
| Migrations fail | stale volume; reset with `docker compose down -v` |
| Frontend 401 loop | Clerk keys from the wrong instance |
| Orchestrator idle | Redis not reachable; check `REDIS_URL` |
| Nothing applies | mock provider not running on 8090 |

## What local cannot prove

Cold-start behaviour, provider rate limits, and real TLS. Those are verified in staging.

## Acceptance criteria

- A new developer reaches a working demo in under 30 minutes following these steps.
- All services documented with ports.
- Failures have documented causes.

## Related documents

- [docker-compose](docker-compose.md)
- [configuration-management](../03-backend/configuration-management.md)
