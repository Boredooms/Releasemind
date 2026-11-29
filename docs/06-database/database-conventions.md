# Database Conventions

## Purpose

Fix naming, typing and structural rules so that every table behaves predictably and SQLx mapping is mechanical.

## Scope

All schema objects. Table definitions in sibling documents.

## Naming

| Object | Convention | Example |
| --- | --- | --- |
| Table | plural `snake_case` | `rollout_stages` |
| Column | `snake_case` | `target_percentage` |
| PK | `id` | `id uuid PRIMARY KEY` |
| FK | `<entity>_id` | `release_id` |
| Unique | `uq_<table>_<cols>` | `uq_releases_project_name` |
| Index | `idx_<table>_<cols>` | `idx_releases_org_created` |
| Partial index | `idx_<table>_<cols>_<cond>` | `idx_outbox_pending` |
| Check | `ck_<table>_<rule>` | `ck_rollout_stages_percentage` |
| Enum-like | `status` with CHECK | — |

## Column standards

| Concern | Rule |
| --- | --- |
| Timestamps | `timestamptz`, never `timestamp`; `created_at DEFAULT now()`, `updated_at` maintained by trigger |
| Soft delete | `deleted_at timestamptz NULL`; partial unique indexes exclude deleted rows |
| Money | `numeric(14,2)` |
| Rates | `numeric(6,4)` in 0–1 range with comment |
| Percentage | `smallint` with `CHECK (percentage BETWEEN 0 AND 100)` |
| JSON | `jsonb` with `CHECK (jsonb_typeof(col) = 'object')` when object expected |
| Booleans | `boolean NOT NULL DEFAULT false`, explicit names (`approval_required`) |
| Text | `text` with `CHECK (length(col) <= n)` rather than `varchar(n)` |
| Enums | `text` + CHECK + index where filtered |
| Version | `version integer NOT NULL DEFAULT 1` for optimistic concurrency where needed |

## Identifiers

UUIDv7 generated application-side (`uuid::Uuid::now_v7()`), not `gen_random_uuid()`, so ids are time-ordered and index-friendly. Provider ids (numeric Flagsmith ids) stored in dedicated `bigint` columns, never as the PK.

## Tenant column

```sql
organization_id uuid NOT NULL REFERENCES organizations(id) ON DELETE RESTRICT
```

`ON DELETE RESTRICT` everywhere; organisation deletion is an application-orchestrated job in FK order, not a cascade, so an accidental delete cannot wipe data silently.

## Foreign keys

- Always indexed on the child side.
- Composite FK where tenant safety matters:

```sql
FOREIGN KEY (organization_id, project_id) REFERENCES projects (organization_id, id)
```

requiring a `UNIQUE (organization_id, id)` on the parent — this makes cross-tenant linking impossible at the schema level.

## Constraints

| Kind | Use |
| --- | --- |
| `CHECK` | enums, ranges, ordering, JSON shape |
| `UNIQUE` | natural keys, dedupe keys, idempotency |
| `EXCLUDE` | none in v1 |
| `DEFERRABLE` | not used (avoids surprising commit-time errors) |

## Triggers

One shared trigger function:

```sql
CREATE OR REPLACE FUNCTION set_updated_at() RETURNS trigger AS $$
BEGIN NEW.updated_at = now(); RETURN NEW; END $$ LANGUAGE plpgsql;
```

Attached to every mutable table. No other triggers except audit immutability guards.

## Idempotency and dedupe tables

```sql
CREATE TABLE idempotency_keys (
  organization_id uuid NOT NULL,
  endpoint text NOT NULL,
  key text NOT NULL,
  request_hash text NOT NULL,
  response_status smallint,
  response_body jsonb,
  created_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (organization_id, endpoint, key)
);
```

## Soft delete rules

- Lists filter `deleted_at IS NULL` in the repository, never in the API.
- Unique constraints use partial indexes: `UNIQUE (project_id, name) WHERE deleted_at IS NULL`.
- Restoring is not supported in v1; a deleted name may be reused.

## JSONB usage policy

Allowed: provider payload snapshots (`observed_state`), audit `before`/`after`, job payloads, policy overrides.
Forbidden: fields that are filtered, sorted or joined (they must be columns).

## SQLx conventions

- Queries use `query!` macros with `.sqlx` offline cache.
- Row structs derive `FromRow`; nullable columns map to `Option<T>`.
- No `SELECT *` in repositories (explicit columns for stable mapping).
- Every tenant query takes `OrganizationScope` as first argument.

## Migration-visible naming

Migrations create objects with names matching this document; reviewers check naming in PR. `ALTER` statements must be online-safe (see [migrations-strategy](migrations-strategy.md)).

## Dependencies

[database-overview](database-overview.md).

## Acceptance criteria

- A schema linter (or review checklist) confirms naming for every new object.
- No `varchar(n)`, no naive timestamps, no `SELECT *`.
- Composite tenant FKs used where parent-child linking occurs.

## Related documents

- [indexes-and-performance](indexes-and-performance.md)
- [migrations-strategy](migrations-strategy.md)
