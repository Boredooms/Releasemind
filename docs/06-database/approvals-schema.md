# Approvals and Decisions Schema

## Purpose

Define the authorisation objects and the immutable guardrail decision records.

## Scope

`approvals`, `release_decisions`, `notification_attempts`.

## approvals

```sql
CREATE TABLE approvals (
  id              uuid PRIMARY KEY,
  organization_id uuid NOT NULL,
  release_id      uuid NOT NULL REFERENCES releases(id) ON DELETE RESTRICT,
  stage_id        uuid REFERENCES rollout_stages(id) ON DELETE RESTRICT,
  kind            text NOT NULL CHECK (kind IN ('stage_advance','rollback','kill_switch')),
  from_percentage smallint CHECK (from_percentage BETWEEN 0 AND 100),
  to_percentage   smallint CHECK (to_percentage BETWEEN 0 AND 100),
  status          text NOT NULL DEFAULT 'pending'
                    CHECK (status IN ('pending','approved','rejected','expired','cancelled')),
  requested_by    uuid NOT NULL REFERENCES users(id),
  requested_at    timestamptz NOT NULL DEFAULT now(),
  expires_at      timestamptz NOT NULL,
  decided_by      uuid REFERENCES users(id),
  decided_at      timestamptz,
  consumed_at     timestamptz,
  reason          text CHECK (length(reason) <= 1000),
  decision_id     uuid,          -- evidence snapshot at request time
  CHECK (expires_at > requested_at),
  CHECK ((status = 'approved') = (decided_at IS NOT NULL AND decided_by IS NOT NULL))
);
CREATE INDEX idx_approvals_pending ON approvals (organization_id, expires_at)
  WHERE status = 'pending';
CREATE INDEX idx_approvals_release ON approvals (release_id, requested_at DESC);
CREATE UNIQUE INDEX uq_approvals_one_pending_per_stage
  ON approvals (stage_id) WHERE status = 'pending' AND kind = 'stage_advance';
```

The partial unique index guarantees at most one pending stage approval per stage, which simplifies concurrent decisions.

## release_decisions

```sql
CREATE TABLE release_decisions (
  id                uuid PRIMARY KEY,
  organization_id   uuid NOT NULL,
  release_id        uuid NOT NULL REFERENCES releases(id) ON DELETE CASCADE,
  stage_id          uuid NOT NULL REFERENCES rollout_stages(id) ON DELETE CASCADE,
  window_start      timestamptz NOT NULL,
  window_end        timestamptz NOT NULL,
  result            text NOT NULL CHECK (result IN ('pass','block','unknown')),
  checks            jsonb NOT NULL,          -- array of {name, observed, threshold, comparator, passed}
  sample_count      integer NOT NULL,
  sufficient        boolean NOT NULL,
  policy_snapshot_hash text NOT NULL,
  telemetry_source  text NOT NULL CHECK (telemetry_source IN ('application','synthetic','mixed')),
  evaluator_version text NOT NULL,
  inputs_hash       text NOT NULL,
  evaluated_at      timestamptz NOT NULL DEFAULT now(),
  UNIQUE (release_id, stage_id, window_start, inputs_hash)
);
CREATE INDEX idx_decisions_release ON release_decisions (release_id, evaluated_at DESC);
CREATE INDEX idx_decisions_result ON release_decisions (organization_id, result, evaluated_at DESC);
```

Immutability: no `UPDATE`/`DELETE` grants for the application role (aside from cascade from release deletion, which is a hard delete path reserved for data purge).

`inputs_hash = sha256(policy_snapshot_hash || window metrics serialised || evaluator_version)`, allowing an auditor to recompute and compare. Deterministic evaluation means the same inputs yield the same `result`; a mismatch indicates a code regression and is treated as an incident in tests.

## notification_attempts

```sql
CREATE TABLE notification_attempts (
  id              uuid PRIMARY KEY,
  organization_id uuid NOT NULL,
  approval_id     uuid REFERENCES approvals(id) ON DELETE CASCADE,
  template        text NOT NULL,
  recipient_hash  text NOT NULL,
  status          text NOT NULL CHECK (status IN ('queued','sent','failed','suppressed')),
  provider_id     text,
  error           text,
  attempted_at    timestamptz NOT NULL DEFAULT now(),
  UNIQUE (approval_id, template, recipient_hash)
);
```

## Access patterns

| Query | Index |
| --- | --- |
| Pending approvals for org | `idx_approvals_pending` |
| Approvals for a release | `idx_approvals_release` |
| Approval by id | PK + org predicate |
| Decisions by result (dashboard) | `idx_decisions_result` |
| Dedupe email | unique on notification_attempts |

## Retention

- `approvals`: 24 months (audit-grade).
- `release_decisions`: 24 months; aggregates retained indefinitely for memory.
- `notification_attempts`: 90 days.

## Security considerations

- `decided_by` must differ from `requested_by` unless policy allows (application rule; DB cannot see policy).
- Approval decisions are audited separately from the row update.
- Expiry is enforced by application clock, not a DB trigger, so tests can freeze time; a sweep marks rows `expired`.

## Testing considerations

- Two concurrent approvals: the unique partial index and `FOR UPDATE` yield one success.
- Expired approval `status` updated by sweep within 60 s.
- Decision recomputation from stored inputs yields the same result.

## Acceptance criteria

- At most one pending stage approval per stage.
- `inputs_hash` reproducible.
- No update path to `release_decisions`.

## Related documents

- [approval-workflow](../08-release-management/approval-workflow.md)
- [guardrail-engine](../08-release-management/guardrail-engine.md)
