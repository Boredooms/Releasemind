# Docker Compose (Local)

## Purpose

Provide a reproducible local stack for dependencies and optional full-system runs.

## Scope

Local only. Not used in staging/production.

## Services

| Service | Image | Port | Notes |
| --- | --- | --- | --- |
| postgres | `postgres:16` | 5432 | db `releasemind`, user `releasemind`, password from `.env` |
| redis | `redis:7-alpine` | 6379 | no persistence (local only) |
| flagsmith-mock | built from repo | 8090 | test provider |
| control-plane | built from repo | 8080 | optional profile `full` |
| integration-ingress | built from repo | 8081 | profile `full` |
| telemetry-engine | built from repo | 8082 | profile `full` |
| orchestrator | built from repo | — | profile `full` |
| maintenance | built from repo | — | profile `full` |

## Reference configuration

```yaml
services:
  postgres:
    image: postgres:16
    environment:
      POSTGRES_USER: releasemind
      POSTGRES_PASSWORD: releasemind
      POSTGRES_DB: releasemind
    ports: ["5432:5432"]
    volumes: ["pgdata:/var/lib/postgresql/data"]
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U releasemind"]
      interval: 5s
  redis:
    image: redis:7-alpine
    ports: ["6379:6379"]
volumes:
  pgdata:
```

## Usage

| Task | Command |
| --- | --- |
| Dependencies only | `docker compose up -d postgres redis` |
| Full stack | `docker compose --profile full up --build` |
| Reset database | `docker compose down -v` |
| Logs | `docker compose logs -f control-plane` |

## Rules

- Volumes are local and disposable; no data of value.
- No production credentials in compose.
- Compose is a convenience; the canonical dev loop is running binaries with `cargo run` for fast reloads.

## Acceptance criteria

- `up -d postgres redis` yields a migratable database.
- Full profile serves the API on 8080.
- Reset procedure documented.

## Related documents

- [local-development](local-development.md)
- [docker-architecture](docker-architecture.md)
