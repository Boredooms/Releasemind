# Supabase Connection Pooling

## Purpose

Choose and configure pooling so five services do not exhaust connections.

## Scope

Pooler URLs, pool sizes and migration connections.

## Endpoints

| Endpoint | Port | Use |
| --- | --- | --- |
| Direct | 5432 | migrations, maintenance jobs, `LISTEN`-free admin work |
| Transaction pooler | 6543 | runtime queries from all services |
| Session pooler | 5432 (pooler host) | only if a feature needs session state; not used in v1 |

## Why transaction pooling

With five services × 10 connections, direct connections exceed small-plan limits. Transaction pooling multiplexes, at the cost of: no session-level `SET`, no prepared statements unless the pooler supports them, and no advisory locks held across transactions.

Two consequences, both accounted for:

1. **Advisory locks** (relay leadership, window closer) are session-scoped. These run on the **direct** connection (`DATABASE_DIRECT_URL`) from a dedicated tiny pool, never through the transaction pooler.
2. **RLS session variable** `app.organization_id` set with `SET LOCAL` inside the transaction — works with transaction pooling because it is transaction-scoped and reset automatically.

## Pool sizes

`SQLx` pool per service:

| Service | Max connections |
| --- | --- |
| control-plane | 10 |
| telemetry-engine | 10 (ingest is the heaviest) |
| ingress | 5 |
| orchestrator (pooled) | 5 |
| orchestrator (direct, locks) | 1 |
| maintenance | 3 |

Total ≈ 34 pooled + 1 direct. Kept well under plan limits; raising requires a review of `db_pool_in_use` metrics.

## URL configuration

```text
DATABASE_URL=postgres://releasemind_app:<pw>@<host>:6543/postgres?sslmode=require&statement_cache_size=0
DATABASE_DIRECT_URL=postgres://releasemind_app:<pw>@<host>:5432/postgres?sslmode=require
```

`statement_cache_size=0` is required for transaction pooling with SQLx prepared statements; missing it produces intermittent "prepared statement does not exist" errors — a documented failure mode.

## Verification

| Check | Expectation |
| --- | --- |
| `select count(*) from pg_stat_activity` under load | < 40 |
| Advisory lock acquired on the direct URL | yes |
| No prepared statement errors in logs for 24 h | yes |
| Migration run uses direct URL | yes |

## Acceptance criteria

- Pool sizes documented and implemented.
- Locks only on the direct connection.
- No prepared-statement errors in staging soak.

## Related documents

- [database-overview](../06-database/database-overview.md)
- [open-questions](../15-implementation/open-questions.md) (Q-03 pooler mode)
