# Row Level Security

## Purpose

Define the RLS policies that provide a database-level backstop for tenant isolation.

## Scope

Tenant tables. Application-level scoping in [tenant-isolation](../02-architecture/tenant-isolation.md).

## Session variable

Each transaction sets:

```sql
SET LOCAL app.organization_id = '00000000-0000-0000-0000-000000000000';
```

Set by the repository layer from `OrganizationScope`; never from request input.

## Policy template

```sql
ALTER TABLE releases ENABLE ROW LEVEL SECURITY;
ALTER TABLE releases FORCE ROW LEVEL SECURITY;

CREATE POLICY releases_tenant_isolation ON releases
  USING (organization_id = current_setting('app.organization_id', true)::uuid)
  WITH CHECK (organization_id = current_setting('app.organization_id', true)::uuid);
```

`current_setting(..., true)` returns NULL when unset → comparison is NULL → no rows visible and inserts rejected. Fail-closed by construction.

## Table coverage

| Table | Policy | Notes |
| --- | --- | --- |
| organizations | `id = current_setting(...)` | tenant root |
| memberships | `organization_id = …` | |
| membership_invitations | `organization_id = …` | public accept path uses a dedicated function |
| projects | `organization_id = …` | |
| api_keys | `organization_id = …` | ingest verifies key before setting tenant |
| integrations | `organization_id = …` | |
| integration_drift | `organization_id = …` | |
| releases | `organization_id = …` | |
| release_changes | `organization_id = …` | |
| release_flags | `organization_id = …` | |
| rollout_stages | `organization_id = …` | |
| release_policies | `organization_id = …` | |
| approvals | `organization_id = …` | |
| release_decisions | `organization_id = …` | |
| telemetry_events | `organization_id = …` | partition-level policies inherited |
| telemetry_windows | `organization_id = …` | |
| incidents | `organization_id = …` | |
| autopsy_reports | `organization_id = …` | |
| audit_logs | `organization_id = …` | INSERT allowed with CHECK |
| outbox_events | `organization_id = …` | relay uses service role |
| background_jobs | `organization_id = …` | |
| users | no RLS (global identity) | access via membership join |
| idempotency_keys | `organization_id = …` | |
| webhook_deliveries | `organization_id IS NULL OR = …` | NULL = unprocessed inbound |
| telemetry_event_ids | no policy (service-only table) | grants restricted |

## Roles

| Role | Purpose | RLS |
| --- | --- | --- |
| `releasemind_app` | services | enforced |
| `releasemind_migrator` | migrations, purge jobs | bypass (table owner) |
| `releasemind_readonly` | support diagnostics | enforced, SELECT only |

`FORCE ROW LEVEL SECURITY` prevents the table owner from bypassing; only `releasemind_migrator` has `BYPASSRLS`.

## Special cases

**Public invitation acceptance**: the endpoint runs a `SECURITY DEFINER` function `accept_invitation(token_hash, user_id)` that:

1. Validates the token inside the function.
2. Derives `organization_id` from the invitation row.
3. Inserts the membership with `WITH CHECK` bypassed via the definer's rights.
4. Is `EXECUTE`-granted only to `releasemind_app`.

**Maintenance sweeps**: the leader uses the migrator role for cross-tenant scans, or iterates organisations setting `app.organization_id` per transaction. Cross-tenant scans are limited to `outbox_events`, `background_jobs`, `telemetry_windows` (window close) and `approvals` (expiry).

**Webhook ingestion**: delivery rows are inserted with `organization_id = NULL` before resolution; the policy permits NULL. Once resolved, the row is updated with the organisation (allowed by `WITH CHECK` because the new value matches the session's tenant — ingestion sets it after lookup).

## Verification

| Test | Expectation |
| --- | --- |
| Query without session variable | zero rows |
| Insert with mismatched org | error |
| Cross-org select | zero rows |
| Migrator bypass | allowed only in migrations/jobs |
| Policy present on every tenant table | schema test enumerating `pg_policies` |

## Performance

Policy predicates use the same leading index column (`organization_id`), so RLS adds a constant filter rather than a scan. Verified with `EXPLAIN` on the top 10 queries.

## Dependencies

[tenant-isolation](../02-architecture/tenant-isolation.md).

## Acceptance criteria

- Every tenant table has `ENABLE` + `FORCE` RLS with a policy.
- A schema test fails if a new tenant table lacks a policy.
- No production code path uses the migrator role for user requests.

## Related documents

- [tenant-isolation-security](../10-security/tenant-isolation-security.md)
- [migrations-strategy](migrations-strategy.md)
