# Render: release-orchestrator

## Purpose

Configuration for the worker that performs provider writes and verification.

## Scope

One Render background worker.

## Settings

| Setting | Value |
| --- | --- |
| Type | Background Worker (Docker) |
| Dockerfile | `services/release-orchestrator/Dockerfile` |
| Start | `./target/release/release-orchestrator` |
| Port | none |
| Instances | **exactly 1** in v1 |
| Restart policy | always |

## Required env

`DATABASE_URL`, `DATABASE_DIRECT_URL`, `REDIS_URL`, `FLAGSMITH_API_URL`, `FLAGSMITH_ORGANIZATION_TOKEN`, `FLAGSMITH_EDGE_URL`, `ENCRYPTION_KEY`, `INTERNAL_SERVICE_SECRET`, `APP_ENV`, `RUST_LOG`, OTLP vars.

## Why one instance

The orchestrator holds the outbox relay leadership and performs ordered provider writes per release. Multiple instances would require a distributed lock per release; that is designed for (advisory locks per release id) but not enabled in v1. Scaling is documented as `instances = 1` with a note that the lock design supports N, pending testing.

## Health

No HTTP port, so liveness is proven by:

1. A heartbeat ping to Better Stack every 60 s (`BETTERSTACK_HEARTBEAT_ORCHESTRATOR_URL`).
2. `outbox_lag_seconds` metric.
3. Absence of `job.execute` spans for > 10 min triggers an alert (A2).

The worker exits non-zero on unrecoverable startup errors so Render restarts it.

## Startup sequence

1. Load config, fail fast on missing required env.
2. Connect DB, verify migrations are current (read `_sqlx_migrations`), refuse to start on mismatch.
3. Connect Redis; degrade to DB-only rate limiting if unavailable.
4. Acquire relay leadership advisory lock.
5. Begin loop: claim → execute → verify → record.

## Graceful shutdown

SIGTERM: stop claiming, finish the in-flight command (up to 20 s), release the lock, exit 0. An interrupted command is recovered by reconciliation on next start ([release-recovery](../08-release-management/release-recovery.md)).

## Verification

- Deploy → logs show "relay leader acquired".
- Trigger a 1 % stage in staging → provider state changes and is verified.
- Kill and restart mid-command → no duplicate write.

## Acceptance criteria

- Exactly one instance.
- Migration check enforced.
- Heartbeat visible in Better Stack.

## Related documents

- [release-orchestrator-service](../03-backend/release-orchestrator-service.md)
- [render-health-checks](render-health-checks.md)
