# Rollout Stages Schema

## Purpose

Define the ordered exposure ladder of a release.

## Scope

`rollout_stages`. Thresholds in [release-policies-schema](release-policies-schema.md).

## Table

```sql
CREATE TABLE rollout_stages (
  id                uuid PRIMARY KEY,
  organization_id   uuid NOT NULL,
  release_id        uuid NOT NULL REFERENCES releases(id) ON DELETE CASCADE,
  position          smallint NOT NULL CHECK (position BETWEEN 1 AND 8),
  percentage        smallint NOT NULL CHECK (percentage BETWEEN 1 AND 100),
  status            text NOT NULL DEFAULT 'pending' CHECK (status IN
                      ('pending','proposed','awaiting_approval','authorized','applying',
                       'active','paused','rolled_back','failed','skipped')),
  threshold_overrides jsonb,         -- per-stage deltas over the release policy
  window_seconds    integer CHECK (window_seconds BETWEEN 60 AND 86400),
  requires_approval boolean NOT NULL DEFAULT true,
  activated_at      timestamptz,
  window_started_at timestamptz,
  window_closes_at  timestamptz,
  completed_at      timestamptz,
  created_at        timestamptz NOT NULL DEFAULT now(),
  updated_at        timestamptz NOT NULL DEFAULT now(),
  UNIQUE (release_id, position),
  UNIQUE (release_id, percentage)
);
CREATE INDEX idx_stages_release ON rollout_stages (release_id, position);
CREATE INDEX idx_stages_open_window ON rollout_stages (window_closes_at)
  WHERE status = 'active';
```

## Invariants

| Invariant | Enforcement |
| --- | --- |
| Positions strictly ascending from 1 | unique + application validation |
| Percentages strictly ascending | unique + application check against siblings |
| Terminal stage exactly 100 % | application check at creation/edit |
| Max 8 stages | application check + `position <= 8` |
| Only one `active` stage per release | partial unique index below |

```sql
CREATE UNIQUE INDEX uq_stages_one_active
  ON rollout_stages (release_id) WHERE status = 'active';
```

## Status semantics

| Status | Meaning |
| --- | --- |
| `pending` | not reached |
| `proposed` | eligible, awaiting decision/approval creation |
| `awaiting_approval` | approval pending |
| `authorized` | approved, queued for application |
| `applying` | provider write in flight |
| `active` | applied and verified |
| `paused` | halted by BLOCK, drift or operator |
| `rolled_back` | reverted by rollback |
| `failed` | application or verification failed |
| `skipped` | passed over by a rollback or cancellation |

## Window fields

`window_started_at` is set when the stage becomes `active`; `window_closes_at = window_started_at + COALESCE(window_seconds, release.window_seconds)`. The telemetry engine closes windows on this boundary. Extending a window updates `window_closes_at` and emits `telemetry.window.extended` (audited).

## Access patterns

| Query | Index |
| --- | --- |
| Stages of a release (ordered) | `idx_stages_release` |
| Active stage for a release | `uq_stages_one_active` |
| Windows due for close | `idx_stages_open_window` |

## Editing rules

- Editable only while the release is `draft` or `ready`.
- Editing replaces `threshold_overrides` and may adjust percentages; the release policy snapshot is not yet taken.
- After `start`, any change requires a new release.

## Retention

Deleted with the release (cascade). History is preserved in `audit_logs` per transition.

## Security considerations

- Stage rows carry `organization_id` for direct RLS scoping even though the release FK implies it.
- Percentage changes after start are impossible at the API layer; the DB has no trigger, so tests assert the repository never issues such an update.

## Testing considerations

- Attempt to insert duplicate position or percentage fails.
- Attempt to mark two stages active fails.
- Stage status transitions tested against the state machine table.

## Acceptance criteria

- Exactly one active stage per running release.
- Terminal stage is 100 %.
- Window close lookups use the partial index (verified by EXPLAIN).

## Related documents

- [rollout-policy](../08-release-management/rollout-policy.md)
- [releases-schema](releases-schema.md)
