# Supabase PostgreSQL

## Purpose

Define the boundary between ReleaseMind and Supabase: what is used, what is deliberately not used, and the connection configuration.

## Scope

Database hosting only. Schema in [06-database](../06-database/database-overview.md).

## What we use

| Capability | Used | Notes |
| --- | --- | --- |
| Managed PostgreSQL | ✅ | the only dependency |
| Connection pooler | ✅ | transaction mode for services, session for migrations |
| Daily backups / PITR | ✅ (plan-dependent) | verify window, see [backup-and-recovery](../06-database/backup-and-recovery.md) |
| Metrics / logs in dashboard | ✅ | operational visibility |
| Auth (GoTrue) | ❌ | Clerk owns identity |
| Storage | ❌ | no file storage in v1 |
| Realtime | ❌ | no websockets in v1 |
| Edge Functions | ❌ | all logic is in Rust services |
| Row Level Security | ✅ | used directly as a Postgres feature, not via Supabase auth helpers |

## Why Supabase and not bare Postgres

Managed operations (backups, patching, metrics) at low cost, standard Postgres wire protocol, and no proprietary client requirement — ReleaseMind talks to it with SQLx over plain Postgres. Migrating to another host later is a connection-string change ([ADR-004](../adr/adr-004-supabase-postgresql.md)).

## Connection configuration

| Variable | Purpose | Pooler |
| --- | --- | --- |
| `DATABASE_URL` | application connections | transaction mode (port 6543 by default in Supabase; confirm in dashboard) |
| `DATABASE_DIRECT_URL` | migrations and long sessions | direct (port 5432) |

Rules:

- `sslmode=require` (verify the CA if the driver allows it; Rustls with webpki roots).
- Pool max 10 per service, min 2, `acquire_timeout` 5 s.
- `statement_timeout` set per connection via `options=-c statement_timeout=5000`.
- Never use the service-role key anywhere: ReleaseMind has no Supabase client.

> **UNVERIFIED:** pooler port numbers, pool size limits per plan, and PITR retention are plan-specific. Confirm in the Supabase dashboard and record actual values here.

## Roles

| Role | Purpose | Privileges |
| --- | --- | --- |
| `releasemind_migrator` | migrations, purge jobs | owner of schema objects, `BYPASSRLS` |
| `releasemind_app` | services | DML on tables, no DDL |
| `releasemind_readonly` | support diagnostics | SELECT, RLS enforced |

Created by `scripts/bootstrap-db-roles.sql` (to be written in M0), passwords stored only in provider env vars.

## Network and security

- TLS required for all connections.
- IP restrictions: Supabase may offer network restrictions by plan; if unavailable, rely on strong credentials + TLS + no public exposure of the DB through application code.
- No superuser usage by the application.
- Extensions: only `pgcrypto` (optional), `pg_trgm` (search), `uuid-ossp` not required (UUIDs generated in Rust).

## Operational practices

| Practice | Detail |
| --- | --- |
| Migrations | run as a pre-deploy job with the direct URL |
| Backups | verify daily backup exists after project creation |
| Monitoring | DB size, connections, CPU, slow queries in Supabase dashboard + OTel metrics from the app |
| Connection exhaustion | pool limits enforced client-side; PgBouncer in front |
| Vacuum | autovacuum tuned for high-churn tables ([indexes-and-performance](../06-database/indexes-and-performance.md)) |

## Failure behaviour

| Failure | Application behaviour |
| --- | --- |
| Connection refused / timeout | readiness 503, retries with breaker |
| Too many connections | requests fail fast with 503; alert |
| Replica lag (if read replicas added) | not used in v1 |
| Region outage | restore procedure ([disaster-recovery](../14-operations/disaster-recovery.md)) |

## Cost awareness

> **UNVERIFIED:** compute hours, storage and egress allowances vary by plan. The demo runs on the free tier if available; production requires a paid plan with backups. Budget tracked in [cost-management](../14-operations/cost-management.md).

## Testing

- CI uses a local Postgres container, not Supabase, so tests are provider-independent.
- A staging connection test verifies SSL and pooler behaviour before each release.
- Migration run against staging on every deploy.

## Dependencies

[database-overview](../06-database/database-overview.md).

## Acceptance criteria

- No Supabase SDK dependency in any crate.
- Only two connection strings are used, with documented roles.
- Backups verified before launch.

## Related documents

- [supabase-project-setup](../12-deployment/supabase-project-setup.md)
- [supabase-connection-pooling](../12-deployment/supabase-connection-pooling.md)
