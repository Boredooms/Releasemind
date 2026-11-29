# Database Implementation Plan

## Purpose

Sequence schema work with expand-only migrations and tested invariants.

## Scope

Migrations and data access.

## Order

| Step | Migration | Contents |
| --- | --- | --- |
| 1 | 0001 | extensions, `organisations`, `users`, `memberships` |
| 2 | 0002 | `projects`, `project_settings` |
| 3 | 0003 | `integrations`, `api_keys`, `webhook_deliveries` |
| 4 | 0004 | `releases`, `rollout_stages` |
| 5 | 0005 | `release_policies`, `approvals` |
| 6 | 0006 | `telemetry_events`, `telemetry_event_ids`, `telemetry_windows` |
| 7 | 0007 | `decisions`, `release_operations` |
| 8 | 0008 | `incidents`, `audit_logs` |
| 9 | 0009 | `outbox_events`, `background_jobs`, `dead_letters` |
| 10 | 0010 | RLS policies, roles, grants |
| 11 | 0011 | indexes for documented query patterns |

## Rules

1. One concern per migration; never edit an applied migration.
2. Constraints first: FKs, CHECKs, unique partial indexes that encode invariants.
3. RLS enabled with the table, not later.
4. `CREATE INDEX CONCURRENTLY` for large tables (separate migration, cannot run in a transaction).
5. Timestamps `timestamptz` default `now()`; ids `uuid` from the application (UUIDv7), except reference tables.
6. Composite tenant FKs `(organization_id, id)` for tenant-owned rows.

## Verification per step

`sqlx migrate run` on a scratch DB, constraint tests, RLS test, schema snapshot diff reviewed.

## Seed data

Demo seed (PayFlow) is a separate script, never a migration.

## Traps

| Trap | Consequence |
| --- | --- |
| Adding NOT NULL with a default to a big table | rewrite + lock |
| RLS after data exists | exposure window |
| Missing partial unique index | duplicate active stages under concurrency |
| Storing JSON where a column belongs | unqueryable invariants |

## Acceptance criteria

- Steps 1–11 applied in order.
- Every invariant has a constraint or a documented application check.
- Schema snapshot committed.

## Related documents

- [database-overview](../06-database/database-overview.md)
- [migrations-strategy](../06-database/migrations-strategy.md)
