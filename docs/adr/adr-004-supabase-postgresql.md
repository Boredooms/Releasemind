# ADR-004: Supabase PostgreSQL as the primary database

## Status

Accepted — 2026-11-28. Supersedes the brief's Neon mention.

## Context

The data model is strongly relational (organisations → projects → releases → stages → decisions → audit) with invariants best expressed as constraints and partial unique indexes. The product needs transactions, RLS for defence in depth, and daily backups without operating a database.

## Decision

Use Supabase-hosted PostgreSQL 15+, accessed directly over SQLx; do not use Supabase's Data API, Auth, Storage or Realtime.

## Rationale

- Real PostgreSQL: constraints, partial indexes, `FOR UPDATE`/advisory locks, RLS.
- Managed backups and a familiar console.
- Connection pooler available for many small services.
- Avoids the lock-in of proprietary data APIs because we only use SQL.

## Consequences

| Positive | Negative |
| --- | --- |
| Full SQL power and constraints | pooler constraints (prepared statements, session state) |
| RLS as a second isolation layer | RLS setup and testing effort |
| Managed backups | region choice is one per project |

Rejected: Neon (comparable; brief mentioned it, but Supabase chosen for console + pooler + RLS tooling), PlanetScale (MySQL, no RLS, no FKs historically), self-hosted Postgres (ops burden).

## Related

- [database-overview](../06-database/database-overview.md)
- [ADR-013](adr-013-shared-database-ownership.md)
