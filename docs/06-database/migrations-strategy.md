# Migrations Strategy

## Purpose

Define how schema changes are authored, reviewed, applied and rolled back safely.

## Scope

`migrations/` directory, SQLx tooling, CI checks and production procedure.

## Tooling

SQLx CLI (`cargo sqlx migrate`). Files: `migrations/<YYYYMMDDHHMMSS>_<description>.sql`, forward-only, applied in lexical order, tracked in `_sqlx_migrations`.

```bash
sqlx migrate add create_releases   # generates timestamped file
sqlx migrate run --database-url "$DATABASE_DIRECT_URL"
sqlx migrate info
```

Naming rules: imperative snake_case (`add_release_operations`), never edit an applied file, never rename.

## Authoring rules

| Rule | Detail |
| --- | --- |
| Forward-only | no `down` migration in production; rollback = a new forward migration |
| Idempotent guards | `CREATE TABLE IF NOT EXISTS` only in bootstrap scripts, not migrations |
| No data loss without expand/contract | see below |
| No long locks | no `ALTER TABLE … ADD COLUMN … DEFAULT non-constant` on big tables |
| Explicit schema | `SET search_path` not used; fully qualified `public.` avoided by convention |
| Transaction | each migration runs in a transaction unless it contains `CREATE INDEX CONCURRENTLY` |
| Separate concurrent index files | one statement per file when `CONCURRENTLY` is required |

## Expand/contract pattern

For a renamed or removed column:

1. **Expand**: add the new column nullable, backfill in batches, dual-write in code.
2. **Migrate**: switch reads, verify.
3. **Contract**: drop the old column in a later release after one deploy cycle.

Never combine add + drop in one migration.

## Zero-downtime rules

| Change | Approach |
| --- | --- |
| Add column | nullable or with constant default (PG 11+ fast default) |
| Add NOT NULL | after backfill, `ALTER … SET NOT NULL` with a validated check |
| Add index | `CREATE INDEX CONCURRENTLY` in its own file |
| Rename | expand/contract |
| Change type | new column + backfill + switch |
| Add FK | `NOT VALID` then `VALIDATE CONSTRAINT` |
| Drop column | after one release of no use |

## Required objects per migration

- Indexes for every new FK.
- RLS policies for any new tenant table (see [row-level-security](row-level-security.md)).
- `updated_at` trigger attachment for mutable tables.
- A comment in the migration header: `-- purpose: … / -- rollback: new migration dropping X`.

## CI verification

| Check | Tool |
| --- | --- |
| Migrations apply from scratch | ephemeral Postgres, `migrate run` |
| Schema matches expected dump | `pg_dump --schema-only` diff against `schema/expected.sql` |
| No destructive statement without approval label | grep for `DROP TABLE`/`DROP COLUMN`, requires `-- destructive:` header |
| SQLx offline cache current | `cargo sqlx prepare --check` |
| Migrations are not modified after merge | checksum guard in CI |

## Production procedure

1. Migration merged to `main` after CI.
2. Deploy pipeline runs `sqlx migrate run` as a pre-deploy job with `DATABASE_DIRECT_URL` (not the pooler).
3. Services then roll out; each asserts schema version ≥ expected at boot.
4. Verification query per migration documented in the PR.
5. On failure: deploy aborts; services are not started against a partial schema.

Backups are taken before destructive migrations (see [backup-and-recovery](backup-and-recovery.md)).

## Data migrations

Prefer application-side backfills via `background_jobs` for large tables. SQL data migrations limited to < 100 000 rows and must be batched with `LIMIT` loops.

## Testing

- Run all migrations on an empty database in CI (every PR).
- Run migrations on a copy of the previous release's schema (staging) before production.
- Backfill jobs have idempotent tests.

## Dependencies

[database-conventions](database-conventions.md).

## Acceptance criteria

- No applied migration is edited (checksum guard).
- Every new tenant table has RLS in the same migration.
- Destructive changes labelled and reviewed.

## Related documents

- [backup-and-recovery](backup-and-recovery.md)
- [supabase-database-configuration](../12-deployment/supabase-database-configuration.md)
