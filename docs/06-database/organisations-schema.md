# Organisations Schema

## Purpose

Define the tenant root table and its settings, which govern isolation, defaults and export behaviour.

## Scope

`organizations` only. Membership in [users-and-memberships-schema](users-and-memberships-schema.md).

## Table

```sql
CREATE TABLE organizations (
  id                     uuid PRIMARY KEY,
  name                   text NOT NULL CHECK (length(name) BETWEEN 2 AND 120),
  slug                   text NOT NULL CHECK (slug ~ '^[a-z0-9][a-z0-9-]{1,38}[a-z0-9]$'),
  clerk_organization_id  text UNIQUE,
  plan                   text NOT NULL DEFAULT 'demo' CHECK (plan IN ('demo','team','enterprise')),
  settings               jsonb NOT NULL DEFAULT '{}'::jsonb
                           CHECK (jsonb_typeof(settings) = 'object'),
  created_by             uuid REFERENCES users(id) ON DELETE SET NULL,
  created_at             timestamptz NOT NULL DEFAULT now(),
  updated_at             timestamptz NOT NULL DEFAULT now(),
  deleted_at             timestamptz
);

CREATE UNIQUE INDEX uq_organizations_slug ON organizations (slug) WHERE deleted_at IS NULL;
CREATE INDEX idx_organizations_clerk ON organizations (clerk_organization_id)
  WHERE clerk_organization_id IS NOT NULL;
```

## Settings keys

| Key | Type | Default | Effect |
| --- | --- | --- | --- |
| `allow_self_approval` | boolean | `false` | permits requester to approve |
| `audit_export_enabled` | boolean | `true` | enables export endpoint |
| `restricted_projects` | boolean | `false` | project membership restricts visibility |
| `default_approval_ttl_seconds` | int | `86400` | default approval TTL |
| `default_window_seconds` | int | `300` | default telemetry window |
| `retention_days_audit` | int | `730` | audit retention (max 730 in v1) |
| `notify_emails` | string[] | `[]` | extra recipients for pause/incident |

Validated in the application on write; the DB only enforces the object shape.

## Constraints and rules

- `slug` immutable after creation (rename allowed on `name` only).
- `clerk_organization_id` nullable: organisations can exist before Clerk org sync.
- Deleting: `deleted_at` set, all access blocked immediately; hard delete after 30 days by maintenance job.

## Access patterns

| Query | Index used |
| --- | --- |
| Fetch by id | PK |
| Fetch by slug (invite links) | `uq_organizations_slug` |
| Map Clerk org → local | `idx_organizations_clerk` |
| List orgs for a user | via `memberships` index |

## Tenant ownership

`organizations` is the tenant root; it has no `organization_id` (its `id` is that value).

## Retention

Retained until hard delete (30 days after soft delete). Settings snapshot retained in audit.

## Dependencies

[users-and-memberships-schema](users-and-memberships-schema.md) (FK cycle resolved: `created_by` is nullable).

## Security considerations

- Every other table's RLS policy references this table's `id`; no cross-org read is possible.
- Slug is public in invitation URLs; it must not encode sensitive information.
- Plan changes are audited (`organization.updated`).

## Testing considerations

- Unique slug with soft-deleted row allows reuse.
- Invalid slug patterns rejected by CHECK.
- Settings round-trip preserves unknown keys (forward compatibility) but rejects wrong types at the API layer.

## Acceptance criteria

- Exactly one organisation row per tenant; no orphan rows.
- Deleting sets `deleted_at` and blocks access in the same request.
- `settings` defaults applied when absent.

## Related documents

- [row-level-security](row-level-security.md)
- [tenant-isolation](../02-architecture/tenant-isolation.md)
