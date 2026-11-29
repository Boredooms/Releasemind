# Supabase Connection Pooling

## Purpose

Choose and configure pooling so five services do not exhaust connections.

## Scope

Pooler URLs, pool sizes and migration connections.

## Endpoints

| Endpoint | Port | Use |
| --- | --- | --- |
| Direct | 5432 | migrations, maintenance jobs, `LISTEN`-free admin work |
| Transaction pooler | 6543 | local runs and tests only |
| Session pooler | 5432 (pooler host) | runtime queries from every deployed service ([ADR-029](../adr/adr-029-render-free-plan-topology.md)) |

## Why transaction pooling (superseded for deployed services)

Verified on the real project (2026-11-30): with sqlx, the transaction pooler intermittently fails queries with `unnamed prepared statement does not exist` even with the statement cache disabled, because Parse and Bind can reach different backends. Deployed services therefore use the session pooler; the reasoning below still applies to local runs.


With five services × 10 connections, direct connections exceed small-plan limits. Transaction pooling multiplexes, at the cost of: no session-level `SET`, no prepared statements unless the pooler supports them, and no advisory locks held across transactions.

Two consequences, both accounted for:

1. **Advisory locks** (relay leadership, window closer) are session-scoped. These run on the **direct** connection (`DATABASE_DIRECT_URL`) from a dedicated tiny pool, never through the transaction pooler.
2. **RLS session variable** `app.organization_id` set with `SET LOCAL` inside the transaction — works with transaction pooling because it is transaction-scoped and reset automatically.

## Pool sizes

`SQLx` pool per service:

| Service | Max connections |
| --- | --- |
| control-plane | 5 |
| telemetry-engine | 3 |
| orchestrator | 3 |
| maintenance | 2 |

Total 13 session connections for the four services in this repository (the separate ingress service has its own pool). Kept well under plan limits; raising requires a review of `db_pool_in_use` metrics.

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
