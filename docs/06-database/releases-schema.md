# Releases Schema

## Purpose

Define the release aggregate, its change links, feature mappings and provider operation records.

## Scope

`releases`, `release_changes`, `release_flags`, `release_operations`.

## releases

```sql
CREATE TABLE releases (
  id                    uuid PRIMARY KEY,
  organization_id       uuid NOT NULL REFERENCES organizations(id) ON DELETE RESTRICT,
  project_id            uuid NOT NULL,
  name                  text NOT NULL CHECK (length(name) BETWEEN 3 AND 120),
  environment           text NOT NULL CHECK (environment IN ('development','staging','production')),
  status                text NOT NULL DEFAULT 'draft' CHECK (status IN
                          ('draft','analyzing','ready','running','awaiting_approval',
                           'paused','rolling_back','rolled_back','completed','cancelled','failed')),
  risk_level            text CHECK (risk_level IN ('low','medium','high','critical')),
  risk_score            smallint CHECK (risk_score BETWEEN 0 AND 100),
  risk_rules_version    smallint,
  risk_signals          jsonb,
  current_stage_id      uuid,
  current_percentage    smallint CHECK (current_percentage BETWEEN 0 AND 100),
  target_percentage     smallint CHECK (target_percentage BETWEEN 0 AND 100),
  kill_switch_active    boolean NOT NULL DEFAULT false,
  policy_snapshot       jsonb NOT NULL,
  policy_snapshot_hash  text NOT NULL,
  window_seconds        integer NOT NULL CHECK (window_seconds BETWEEN 60 AND 86400),
  version               integer NOT NULL DEFAULT 1,
  created_by            uuid REFERENCES users(id),
  started_at            timestamptz,
  completed_at          timestamptz,
  created_at            timestamptz NOT NULL DEFAULT now(),
  updated_at            timestamptz NOT NULL DEFAULT now(),
  deleted_at            timestamptz,
  FOREIGN KEY (organization_id, project_id)
    REFERENCES projects (organization_id, id) ON DELETE RESTRICT,
  UNIQUE (organization_id, id)
);
CREATE UNIQUE INDEX uq_releases_project_name
  ON releases (project_id, lower(name)) WHERE deleted_at IS NULL;
CREATE INDEX idx_releases_org_created ON releases (organization_id, created_at DESC);
CREATE INDEX idx_releases_active
  ON releases (organization_id, status) WHERE status IN ('running','awaiting_approval','paused');
CREATE INDEX idx_releases_project ON releases (project_id, created_at DESC);
```

`policy_snapshot` freezes the thresholds in force at start, so later policy edits cannot rewrite history. `policy_snapshot_hash` is included in decision inputs.

## release_changes

```sql
CREATE TABLE release_changes (
  id              uuid PRIMARY KEY,
  organization_id uuid NOT NULL,
  release_id      uuid NOT NULL REFERENCES releases(id) ON DELETE CASCADE,
  provider        text NOT NULL DEFAULT 'github' CHECK (provider IN ('github','manual')),
  pr_number       integer,
  commit_sha      text,
  commit_range    text,
  title           text,
  author          text,
  files_changed   integer,
  additions       integer,
  deletions       integer,
  changed_paths   jsonb,            -- capped 500 entries
  ci_status       text CHECK (ci_status IN ('success','failure','pending','unknown')),
  created_at      timestamptz NOT NULL DEFAULT now(),
  UNIQUE (release_id, provider, commit_sha)
);
CREATE INDEX idx_changes_release ON release_changes (release_id);
```

## release_flags

```sql
CREATE TABLE release_flags (
  id              uuid PRIMARY KEY,
  organization_id uuid NOT NULL,
  release_id      uuid NOT NULL REFERENCES releases(id) ON DELETE CASCADE,
  feature_key     text NOT NULL,
  segment_key     text,
  segment_id      bigint,          -- provider numeric id, when known
  environment     text NOT NULL,
  created_at      timestamptz NOT NULL DEFAULT now(),
  UNIQUE (release_id, feature_key)
);
```

## release_operations

```sql
CREATE TABLE release_operations (
  id                uuid PRIMARY KEY,
  organization_id   uuid NOT NULL,
  release_id        uuid NOT NULL REFERENCES releases(id) ON DELETE RESTRICT,
  stage_id          uuid,
  operation_type    text NOT NULL CHECK (operation_type IN
                      ('apply_percentage','verify','rollback','kill_switch','probe')),
  operation_key     text NOT NULL,
  attempt           smallint NOT NULL DEFAULT 1,
  status            text NOT NULL CHECK (status IN
                      ('in_flight','applied','failed','orphaned','no_op')),
  desired_state     jsonb NOT NULL,
  observed_state    jsonb,
  provider_request_id text,
  provider_status   smallint,
  error_code        text,
  error_message     text,
  started_at        timestamptz NOT NULL DEFAULT now(),
  completed_at      timestamptz,
  verified_at       timestamptz,
  UNIQUE (operation_key)
);
CREATE INDEX idx_operations_release ON release_operations (release_id, started_at DESC);
CREATE INDEX idx_operations_inflight ON release_operations (started_at)
  WHERE status = 'in_flight';
```

Rule: `status = 'applied'` requires `verified_at IS NOT NULL`.

```sql
ALTER TABLE release_operations ADD CONSTRAINT ck_applied_requires_verified
  CHECK (status <> 'applied' OR verified_at IS NOT NULL);
```

## Access patterns

| Query | Index |
| --- | --- |
| Release list by org/status | `idx_releases_org_created`, `idx_releases_active` |
| Release by id (scoped) | PK + org predicate |
| Changes for a release | `idx_changes_release` |
| Operations for verification | `idx_operations_release` |
| Orphan detection | `idx_operations_inflight` |

## Retention

- `releases`: retained indefinitely (release memory), soft delete only.
- `release_changes`: retained with release.
- `release_operations`: 24 months, then aggregated counts retained.
- Payload columns truncated to 8 KiB with a `truncated` flag in JSON.

## Security considerations

- `changed_paths` can reveal repository structure; tenant-scoped only.
- Provider error messages stored truncated and redacted (no tokens).
- Direct writes to `status` are only allowed through the state machine function.

## Testing considerations

- Illegal status values rejected by CHECK (mirrors the Rust enum).
- `ck_applied_requires_verified` prevents false "applied" records.
- Duplicate `operation_key` rejected.

## Acceptance criteria

- Status enum equals [project-terminology](../00-governance/project-terminology.md).
- Policy snapshot immutable after start (no update path).
- Every applied operation has a verification timestamp.

## Related documents

- [rollout-stages-schema](rollout-stages-schema.md)
- [release-state-machine](../08-release-management/release-state-machine.md)
