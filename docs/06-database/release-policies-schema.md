# Release Policies Schema

## Purpose

Define guardrail thresholds, approval rules and rollback configuration at organisation, project and release scope.

## Scope

`release_policies`. Snapshot copy lives in `releases.policy_snapshot`.

## Design

Three scopes with inheritance: organisation defaults → project defaults → release policy. Resolution happens in the application; the effective policy is snapshotted into the release at start.

## Table

```sql
CREATE TABLE release_policies (
  id                        uuid PRIMARY KEY,
  organization_id           uuid NOT NULL REFERENCES organizations(id) ON DELETE RESTRICT,
  project_id                uuid,          -- null = organisation default
  release_id                uuid REFERENCES releases(id) ON DELETE CASCADE, -- null = project/org scope
  scope                     text NOT NULL CHECK (scope IN ('organization','project','release')),
  max_payment_failure_rate  numeric(5,2) NOT NULL DEFAULT 1.50
                              CHECK (max_payment_failure_rate BETWEEN 0 AND 100),
  max_error_rate            numeric(5,2) NOT NULL DEFAULT 2.00
                              CHECK (max_error_rate BETWEEN 0 AND 100),
  max_p95_latency_ms        integer NOT NULL DEFAULT 500
                              CHECK (max_p95_latency_ms BETWEEN 1 AND 600000),
  minimum_sample_count      integer NOT NULL DEFAULT 100
                              CHECK (minimum_sample_count BETWEEN 0 AND 1000000),
  approval_required_for_every_stage boolean NOT NULL DEFAULT true,
  approval_ttl_seconds      integer NOT NULL DEFAULT 86400
                              CHECK (approval_ttl_seconds BETWEEN 300 AND 604800),
  auto_advance              boolean NOT NULL DEFAULT false,
  rollback_mode             text NOT NULL DEFAULT 'previous_percentage'
                              CHECK (rollback_mode IN ('previous_percentage','disable_feature')),
  rollback_requires_approval boolean NOT NULL DEFAULT true,
  auto_rollback_on_block    boolean NOT NULL DEFAULT false,
  kill_switch_enabled       boolean NOT NULL DEFAULT true,
  protected_checks          text[] NOT NULL DEFAULT '{payment_failure_rate,error_rate,p95_latency,sample_sufficiency}',
  created_at                timestamptz NOT NULL DEFAULT now(),
  updated_at                timestamptz NOT NULL DEFAULT now(),
  CONSTRAINT ck_policy_scope CHECK (
    (scope = 'organization' AND project_id IS NULL AND release_id IS NULL) OR
    (scope = 'project'      AND project_id IS NOT NULL AND release_id IS NULL) OR
    (scope = 'release'      AND project_id IS NOT NULL AND release_id IS NOT NULL))
);
CREATE UNIQUE INDEX uq_policy_org_default ON release_policies (organization_id)
  WHERE scope = 'organization';
CREATE UNIQUE INDEX uq_policy_project ON release_policies (project_id)
  WHERE scope = 'project';
CREATE UNIQUE INDEX uq_policy_release ON release_policies (release_id)
  WHERE scope = 'release';
```

## Cross-field rules (application-enforced)

| Rule | Error |
| --- | --- |
| `auto_advance = true` requires `approval_required_for_every_stage = false` | `policy.invalid_threshold` |
| `auto_advance = true` forbidden when `protected_checks` non-empty and `kill_switch_enabled = false` | `policy.invalid_threshold` |
| `auto_rollback_on_block = true` requires `rollback_requires_approval = false` | `policy.invalid_threshold` |
| `approval_ttl_seconds` ≤ `window_seconds × stage_count` is **not** required, but a TTL shorter than one window is warned in the UI | warning only |

## Stage overrides

Per-stage deltas live in `rollout_stages.threshold_overrides` as `{ "max_error_rate": 1.0, "minimum_sample_count": 500 }`. Only the four numeric thresholds are overridable; approval and rollback settings are release-scoped only.

## Access patterns

| Query | Index |
| --- | --- |
| Org default | `uq_policy_org_default` |
| Project default | `uq_policy_project` |
| Release override | `uq_policy_release` |

## Retention

Policies retained for the life of the parent. Release-scope rows retained with the release. Historical effective policies are recoverable from `releases.policy_snapshot` and audit diffs.

## Security considerations

- Only `policy:manage` may write.
- Tightening thresholds mid-release is not possible (snapshot); loosening is likewise blocked — this prevents an operator from editing policy to bypass a failing guardrail.
- Policy changes are audited with before/after values.

## Testing considerations

- Scope constraint rejects invalid combinations.
- Inheritance resolution: release → project → org determined by the first present, and the snapshot equals the resolved values.
- Pessimistic defaults validated (`auto_advance=false`, approval required).

## Acceptance criteria

- Effective snapshot is reproducible from rows (test re-resolves and compares hash).
- No path modifies a snapshot.
- Defaults match [validation-strategy](../03-backend/validation-strategy.md).

## Related documents

- [guardrail-engine](../08-release-management/guardrail-engine.md)
- [rollback-policy](../08-release-management/rollback-policy.md)
