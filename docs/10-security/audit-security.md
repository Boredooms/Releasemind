# Audit Security

## Purpose

Define the integrity, immutability and access rules for the audit trail.

## Scope

`audit_logs` and audit APIs.

## Properties

| Property | Requirement | Enforcement |
| --- | --- | --- |
| Append-only | no UPDATE/DELETE in application code | DB grants: service role has INSERT/SELECT only |
| Complete | every state change writes a row | repository helper; test of transition coverage |
| Attributable | actor type + id always present | NOT NULL, checked enum |
| Ordered | `occurred_at` monotonic per aggregate in practice | server clock, no client timestamps |
| Scoped | org id always present | NOT NULL + RLS |
| Retention | 24 months minimum | policy; deletion job with explicit config |
| Tamper evidence | hash chain per org (roadmap) | v1: no; documented gap |

## Why no client timestamps

A client clock could reorder history or backdate an approval. Audit timestamps come from the server only.

## Access

| Role | Read org audit | Read all |
| --- | --- | --- |
| owner/admin | yes | — |
| approver | yes (release-scoped) | — |
| developer/viewer | no (configurable) | — |
| platform operator | — | via DB only, break-glass |

Export requires `audit:read` and is itself audited (`audit.exported`), including the filter used and row count.

## Immutability gap (documented, accepted in v1)

A database superuser could alter rows. Mitigations: no application path deletes audit rows; backups retained; access limited to one operator. A hash chain (`prev_hash`, `row_hash`) is planned for v1.1 and specified here:

```text
row_hash = sha256(prev_hash || canonical_json(row_without_hash))
```

Verification endpoint returns the first index where the chain breaks.

## Sensitive content

Audit rows must not contain secrets or full request bodies. `before`/`after` contain only changed fields of allowlisted types (status, percentage, role, threshold values).

## Testing

- Attempt UPDATE/DELETE via service role → permission denied.
- Every transition writes exactly one row.
- Export audited with filter snapshot.
- No secret-shaped string in audit fixtures.

## Acceptance criteria

- DB grants enforce append-only.
- Audit coverage test passes for all transitions.
- Gap documented, roadmap item exists.

## Related documents

- [audit-schema](../06-database/audit-schema.md)
- [authorization-security](authorization-security.md)
