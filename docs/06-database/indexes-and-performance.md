# Indexes and Performance

## Purpose

Define the index strategy, query budgets and the method for validating a query plan.

## Scope

All tables. Concurrency in [concurrency-model](../03-backend/concurrency-model.md).

## Principles

1. Every foreign key is indexed.
2. Every tenant filter starts with `organization_id`.
3. Partial indexes express hot subsets (`WHERE status = 'pending'`).
4. Composite order follows equality → range → sort.
5. No index is added without a query that uses it.

## Index inventory (material)

| Table | Index | Serves |
| --- | --- | --- |
| releases | `(organization_id, created_at DESC)` | release list |
| releases | `(organization_id, status) WHERE status IN (…)` | active releases |
| releases | `(project_id, lower(name)) UNIQUE WHERE deleted_at IS NULL` | name uniqueness |
| rollout_stages | `(release_id, position)` | stage rail |
| rollout_stages | `(release_id) UNIQUE WHERE status='active'` | one active stage |
| rollout_stages | `(window_closes_at) WHERE status='active'` | window closer |
| approvals | `(organization_id, expires_at) WHERE status='pending'` | approval queue |
| approvals | `(stage_id) UNIQUE WHERE status='pending' AND kind='stage_advance'` | one pending |
| release_decisions | `(release_id, evaluated_at DESC)` | decision center |
| telemetry_events | `(organization_id, release_id, occurred_at DESC)` | charts |
| telemetry_windows | `(release_id, window_start DESC)` | observatory |
| audit_logs | `(organization_id, occurred_at DESC, id DESC)` | audit list |
| audit_logs | `(release_id, occurred_at DESC)` | timeline |
| outbox_events | `(available_at) WHERE dispatched_at IS NULL` | relay |
| background_jobs | `(priority, run_at) WHERE status='pending'` | claims |
| integrations | `(organization_id) WHERE deleted_at IS NULL` | settings |
| idempotency_keys | PK `(organization_id, endpoint, key)` | replay |

## Query budgets

| Query | Budget | Method |
| --- | --- | --- |
| Release list (50) | 40 ms | index scan + limit |
| Release detail with stages | 25 ms | 3 queries or one join |
| Timeline page (200) | 80 ms | `idx_audit_release` |
| Observatory windows (72) | 60 ms | `idx_tw_release` |
| Outbox claim (20) | 15 ms | partial index + `SKIP LOCKED` |
| Audit export (5 000) | 400 ms | index scan, or async job above that |

## Plan validation procedure

1. Run `EXPLAIN (ANALYZE, BUFFERS)` with representative row counts (generate with `pgbench` or fixtures).
2. Require: no `Seq Scan` on tables > 10 000 rows for OLTP paths.
3. Record the plan in the PR description for new queries.
4. Add to `tests/query_plans` as a regression check using `EXPLAIN` assertions where stable.

## Anti-patterns

| Banned | Fix |
| --- | --- |
| `SELECT *` | explicit columns |
| `ORDER BY` without index on large sets | add covering index |
| `LIKE '%x%'` on large text | trigram index or remove the feature |
| `OFFSET` pagination | keyset |
| Counting rows for UI badges on every request | cached counters or partial index count |
| Unbounded `IN` lists | cap at 100, reject above |

## Maintenance

- Autovacuum tuned for high-churn tables (`outbox_events`, `background_jobs`, `telemetry_events`) with lower `autovacuum_vacuum_scale_factor` (0.05).
- `ANALYZE` after bulk loads (fixtures, imports).
- Index bloat check monthly; rebuild concurrently (`REINDEX INDEX CONCURRENTLY`).
- Unused index report from `pg_stat_user_indexes` reviewed quarterly.

## Connection and statement tuning

| Setting | Value |
| --- | --- |
| `statement_timeout` (app) | 5 s |
| `statement_timeout` (maintenance) | 30 s |
| `idle_in_transaction_session_timeout` | 10 s |
| `lock_timeout` | 3 s |
| Pool max | 10 per service |

## Dependencies

[database-conventions](database-conventions.md).

## Acceptance criteria

- Every index in the inventory is used by at least one documented query.
- Budgets verified in load tests.
- No sequential scan on large tables in OLTP paths (EXPLAIN check).

## Related documents

- [scalability-strategy](../02-architecture/scalability-strategy.md)
- [load-testing](../11-testing/load-testing.md)
