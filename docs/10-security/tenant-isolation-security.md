# Tenant Isolation Security

## Purpose

Define the defence-in-depth layers that prevent cross-tenant access.

## Scope

Database, application, cache, events, logs.

## Layers

| Layer | Control |
| --- | --- |
| 1. Token | Membership verified per request; org from header must match a membership |
| 2. Handler | Permission extractor; handler receives `OrganizationScope` only |
| 3. Repository | Every tenant query takes the scope; no unscoped query compiles without it |
| 4. Foreign keys | Composite `(organization_id, id)` FKs make cross-tenant links impossible |
| 5. RLS | `current_setting('app.organization_id')` policy, fail-closed |
| 6. Cache | Keys prefixed with org id |
| 7. Events | Envelope carries org id; consumers validate against the aggregate owner |
| 8. Logs | Org id as a field; no payload dumps |

## The 404 rule

A request for another tenant's resource must look identical to a request for a nonexistent resource. Returning 403 leaks existence and enables enumeration.

Implementation: repositories filter by org; missing rows produce `NotFound` → 404.

## Background work

Cross-tenant scans are limited to outbox relay, job claim and window close. Each iterates per organisation setting the session variable, or runs as the migrator role with a documented purpose. No user request path uses the migrator role.

## Verification

| Test | Expectation |
| --- | --- |
| Substitute another org's release id | 404 |
| Omit org header with multiple memberships | 400 |
| Send a foreign org id in a header | 404 |
| Query without session var (RLS test) | zero rows |
| Redis key inspection | org prefix present |
| Event with mismatched org | rejected by consumer |

## Incident response

If a leak is suspected: pause cross-tenant jobs, rotate credentials, review `audit_logs` for anomalous reads (added in v1.1 as read auditing for sensitive resources), notify affected tenants per [data-privacy](data-privacy.md).

## Acceptance criteria

- All layers implemented (not just one).
- 12-resource matrix passes.
- No production path bypasses RLS.

## Related documents

- [row-level-security](../06-database/row-level-security.md)
- [threat-model](threat-model.md)
