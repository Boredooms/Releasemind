# Supabase Database Configuration

## Purpose

Configure PostgreSQL settings and extensions ReleaseMind requires.

## Scope

Database-level configuration.

## Extensions

| Extension | Purpose |
| --- | --- |
| `pgcrypto` | `gen_random_uuid()` if not built in |
| `pg_stat_statements` | query analysis (available on Supabase) |

No `uuid-ossp` (deprecated preference), no PostGIS, no custom extensions.

## Settings that matter

| Setting | Recommendation | Reason |
| --- | --- | --- |
| `statement_timeout` | 15 s for app role | prevents runaway queries |
| `idle_in_transaction_session_timeout` | 30 s | releases locks |
| `lock_timeout` | 5 s | fail fast instead of queueing |
| `timezone` | `UTC` | all timestamps UTC |
| `default_transaction_isolation` | `read committed` | sufficient; explicit serializable not needed |
| `max_connections` | plan default; use the pooler | see pooling doc |

Set per role where possible:

```sql
alter role releasemind_app set statement_timeout = '15s';
alter role releasemind_app set idle_in_transaction_session_timeout = '30s';
alter role releasemind_app set lock_timeout = '5s';
```

## RLS prerequisites

The app role is **not** a superuser and does not have `BYPASSRLS`, so policies apply. Migrations run as a role that owns the tables; ownership bypasses RLS only for that role, which is why migrations never serve requests.

## Time and locale

All `timestamptz`; no `timestamp without time zone` columns. Application code formats for display.

## Logging

`log_min_duration_statement = 500ms` (if configurable on the plan) to catch slow queries. Slow-query review is part of [database-operations](../14-operations/database-operations.md).

## Backups

Daily automated backups per plan; retention per plan. PITR only if available. Restore drill documented in [backup-and-restore](backup-and-restore.md).

## Verification

- `show timezone;` → UTC.
- Statement timeout applies to the app role.
- `select current_setting('is_superuser');` → off.

## Acceptance criteria

- Extensions limited to the list.
- Timeouts set per role.
- App role cannot bypass RLS.

## Related documents

- [database-conventions](../06-database/database-conventions.md)
- [row-level-security](../06-database/row-level-security.md)
