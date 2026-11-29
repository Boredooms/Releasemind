# Projects Schema

## Purpose

Define software projects: the container for releases, integrations and policy defaults.

## Scope

`projects`. API keys in [api-keys-schema](api-keys-schema.md); integrations in [integrations-schema](integrations-schema.md).

## Table

```sql
CREATE TABLE projects (
  id                     uuid PRIMARY KEY,
  organization_id        uuid NOT NULL REFERENCES organizations(id) ON DELETE RESTRICT,
  name                   text NOT NULL CHECK (length(name) BETWEEN 2 AND 80),
  slug                   text NOT NULL CHECK (slug ~ '^[a-z0-9][a-z0-9-]{1,38}[a-z0-9]$'),
  description            text CHECK (length(description) <= 500),
  repository_full_name   text,       -- e.g. 'payflow/payments'
  default_branch         text DEFAULT 'main',
  default_environment    text NOT NULL DEFAULT 'production'
                           CHECK (default_environment IN ('development','staging','production')),
  settings               jsonb NOT NULL DEFAULT '{}'::jsonb,
  created_by             uuid REFERENCES users(id),
  created_at             timestamptz NOT NULL DEFAULT now(),
  updated_at             timestamptz NOT NULL DEFAULT now(),
  deleted_at             timestamptz,
  UNIQUE (organization_id, id)                 -- enables composite tenant FKs
);

CREATE UNIQUE INDEX uq_projects_org_slug
  ON projects (organization_id, slug) WHERE deleted_at IS NULL;
CREATE INDEX idx_projects_org_created
  ON projects (organization_id, created_at DESC) WHERE deleted_at IS NULL;
CREATE INDEX idx_projects_repo
  ON projects (organization_id, repository_full_name);
```

## Settings keys

| Key | Type | Purpose |
| --- | --- | --- |
| `flagsmith_project_id` | number | mapped provider project |
| `flagsmith_environment` | string | mapped environment name |
| `risk_paths` | string[] | glob patterns contributing risk |
| `telemetry_window_seconds` | number | default window override |
| `require_github_link` | boolean | blocks release creation without a PR |

## Access patterns

| Query | Index |
| --- | --- |
| List org projects | `idx_projects_org_created` |
| Get by id within org | PK + org predicate |
| Find by repository (webhook routing) | `idx_projects_repo` |

## Tenant ownership

`organization_id` mandatory. Composite `UNIQUE (organization_id, id)` allows child tables to enforce tenancy by FK.

## Retention

Soft delete; hard delete after 30 days, cascading (application-ordered) to releases, integrations, keys and policy defaults. Audit rows retained.

## Security considerations

- `settings` may contain provider ids, never provider secrets.
- Project deletion requires `project:delete` and typed confirmation.
- Repository name is not secret but is not exposed cross-tenant.

## Testing considerations

- Duplicate slug in same org rejected; same slug in different orgs allowed.
- Composite FK prevents attaching a release from another org (test inserts cross-org rows and expects FK failure).

## Acceptance criteria

- Every release, integration and API key references a project in the same organisation (enforced by composite FKs).
- Slug uniqueness scoped per organisation and excludes deleted rows.

## Related documents

- [releases-schema](releases-schema.md)
- [database-conventions](database-conventions.md)
