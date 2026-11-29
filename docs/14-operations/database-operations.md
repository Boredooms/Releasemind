# Database Operations

## Purpose

Define routine database tasks and their safety rules.

## Scope

Supabase PostgreSQL operations.

## Routine

| Task | Cadence | Notes |
| --- | --- | --- |
| Backup status check | weekly | confirm last successful backup |
| Slow query review | weekly | `pg_stat_statements` top 20 |
| Bloat/vacuum check | monthly | autovacuum defaults usually suffice |
| Index usage review | monthly | drop unused indexes only after 30 days of data |
| Connection count | daily (implicit via alerts) | pool sizes documented |
| Retention purge verification | weekly | rows deleted per policy |

## Migrations

1. Write expand-only SQL.
2. Test on a scratch database with production-like data volume (or a subset).
3. Run with `DATABASE_DIRECT_URL` from CI/manual, before deploying dependent code.
4. Verify: `_sqlx_migrations` version matches, `sqlx migrate info` clean.
5. Destructive steps are a **separate later migration** after the code that used the old shape is gone.

## Dangerous operations

| Operation | Rule |
| --- | --- |
| `ALTER TABLE … ADD COLUMN … NOT NULL` | add nullable, backfill, then constrain |
| Index creation | `CREATE INDEX CONCURRENTLY` |
| Large delete | batched, with sleep, monitored |
| Table rewrite | announce a maintenance window |
| `DROP` | two-step with a release between |

## Restore

Follow [backup-and-restore](../12-deployment/backup-and-restore.md); pause workers first.

## Access

Only the migration/ops role has DDL. App role has DML only. Break-glass access recorded in the ops log.

## Verification queries

```sql
select count(*) from pg_stat_activity where state <> 'idle';
select relname, seq_scan, idx_scan from pg_stat_user_tables order by seq_scan desc limit 10;
select * from _sqlx_migrations order by version desc limit 5;
```

## Acceptance criteria

- No destructive DDL in a code deploy.
- Slow queries reviewed weekly with actions recorded.
- Restore drill cadence honoured.

## Related documents

- [migrations-strategy](../06-database/migrations-strategy.md)
- [indexes-and-performance](../06-database/indexes-and-performance.md)
