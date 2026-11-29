# Supabase Project Setup

## Purpose

Create and configure the PostgreSQL project used by ReleaseMind.

## Scope

One project per environment.

## Steps

1. Create organisation (if new) and project: name `releasemind-prod`, region nearest the users, strong DB password (stored in a password manager).
2. Save the connection details: host, port `5432` (direct) and `6543` (pooler), database `postgres`, user.
3. Disable the Data API exposure you do not need: ReleaseMind uses the database directly, not PostgREST or Supabase Auth. Keep the anon key unused and out of the frontend.
4. Enable point-in-time recovery if the plan offers it; otherwise confirm daily backups.
5. Create a dedicated application role:

```sql
create role releasemind_app login password '<generated>';
grant connect on database postgres to releasemind_app;
grant usage on schema public to releasemind_app;
grant select, insert, update, delete on all tables in schema public to releasemind_app;
alter default privileges in schema public grant select, insert, update, delete on tables to releasemind_app;
```

6. Keep the migration role separate: migrations run as a role with DDL rights, not the app role.
7. Run migrations from CI/a workstation against `DATABASE_DIRECT_URL`.
8. Verify: `select current_user, version();` via the app role.

## What ReleaseMind does not use

| Supabase feature | Used? |
| --- | --- |
| PostgREST / Data API | no |
| Supabase Auth | no (Clerk) |
| Storage | no |
| Realtime | no |
| Edge Functions | no |

Stating this prevents accidental coupling and unnecessary attack surface.

## Verification

- App role can CRUD but cannot `create table`.
- Direct and pooled connections both work.
- Backup policy visible in the dashboard.

## Acceptance criteria

- Separate project per environment.
- App role least-privilege.
- No Supabase key shipped to the browser.

## Related documents

- [supabase-postgresql](../07-integrations/supabase-postgresql.md)
- [ADR-004](../adr/adr-004-supabase-postgresql.md)
