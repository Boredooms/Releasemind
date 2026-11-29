# Audit Schema

## Purpose

Define the append-only audit table that underpins timelines, incident reconstruction and compliance evidence.

## Scope

`audit_logs`. API in [audit-api](../05-api/audit-api.md).

## Table

```sql
CREATE TABLE audit_logs (
  id              uuid PRIMARY KEY,
  organization_id uuid NOT NULL REFERENCES organizations(id) ON DELETE RESTRICT,
  occurred_at     timestamptz NOT NULL DEFAULT now(),
  actor_type      text NOT NULL CHECK (actor_type IN ('user','system','integration','worker')),
  actor_id        uuid,
  actor_label     text,             -- e.g. 'orchestrator', 'github-app'
  action          text NOT NULL CHECK (length(action) <= 80),
  subject_type    text NOT NULL CHECK (subject_type IN
                    ('organization','member','project','integration','release','stage',
                     'approval','decision','incident','apikey','telemetry_key','system')),
  subject_id      uuid,
  release_id      uuid,
  result          text NOT NULL CHECK (result IN ('success','failure','denied')),
  before          jsonb,
  after           jsonb,
  correlation_id  uuid,
  request_id      text,
  ip_hash         text,             -- sha256(ip || org_salt), optional
  user_agent      text
);
CREATE INDEX idx_audit_org_time ON audit_logs (organization_id, occurred_at DESC, id DESC);
CREATE INDEX idx_audit_release ON audit_logs (release_id, occurred_at DESC);
CREATE INDEX idx_audit_actor ON audit_logs (organization_id, actor_id, occurred_at DESC);
CREATE INDEX idx_audit_action ON audit_logs (organization_id, action, occurred_at DESC);
CREATE INDEX idx_audit_subject ON audit_logs (organization_id, subject_type, subject_id);
```

## Immutability

```sql
REVOKE UPDATE, DELETE ON audit_logs FROM releasemind_app;
GRANT INSERT, SELECT ON audit_logs TO releasemind_app;
```

Additional guard trigger rejecting `UPDATE`/`DELETE` even for the owner role (except a maintenance purge function run by `releasemind_migrator`).

## Content rules

| Rule | Reason |
| --- | --- |
| `before`/`after` contain only changed fields | size and clarity |
| Secret-like values replaced with `"[redacted]"` at write time | no secret at rest |
| Free-text truncated to 500 chars per field | avoid PII sprawl |
| `actor_id` NULL only for `system` | accountability |
| One row per state change, written in the same transaction | atomicity |

## Action coverage

Every mutating repository function writes an audit row. The list of actions is canonical in [audit-api](../05-api/audit-api.md). A test enumerates mutating handlers and asserts each emits at least one action in the list.

## Access patterns

| Query | Index |
| --- | --- |
| Timeline for a release | `idx_audit_release` |
| Org audit list with filters | `idx_audit_org_time` |
| Actor history | `idx_audit_actor` |
| Action search | `idx_audit_action` |
| Subject lookup | `idx_audit_subject` |

## Retention

24 months default (`organizations.settings.retention_days_audit`, max 730). Purge in 5 000-row batches via the maintenance worker, never `TRUNCATE`, never inside a long transaction.

## Security considerations

- RLS enforces `organization_id` even for read replicas.
- `ip_hash` is salted per organisation; raw IPs are never stored.
- Audit reads require `audit:read`; export additionally requires the org setting.
- Audit rows must not be included in database snapshots shared outside the tenant's region where avoidable.

## Testing considerations

- `UPDATE audit_logs` raises an error for the app role.
- Every state transition produces exactly one row with the same `correlation_id` as the outbox event.
- Purge respects retention and never deletes recent rows.

## Acceptance criteria

- No endpoint can mutate or delete audit rows.
- Audit row count for the demo session equals the number of transitions + decisions + approvals.
- Timeline reconstruction requires only this table plus decisions and approvals.

## Related documents

- [audit-security](../10-security/audit-security.md)
- [data-retention](data-retention.md)
