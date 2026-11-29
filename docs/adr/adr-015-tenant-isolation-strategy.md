# ADR-015: Tenant isolation by shared schema + scoped queries + RLS

## Status

Accepted — 2026-11-28.

## Context

Multi-tenancy options: database per tenant, schema per tenant, or shared tables with a tenant column. The product targets small organisations with a shared demo, so operational simplicity matters, but cross-tenant leakage would be catastrophic.

## Decision

Shared tables with `organization_id` on every tenant-owned row, enforced in four layers: (1) permission extractor producing `OrganizationScope`, (2) repositories that require the scope, (3) composite foreign keys `(organization_id, id)`, (4) PostgreSQL row-level security with a fail-closed session variable. Foreign resources return 404.

## Rationale

- One migration stream, one backup, simple reporting.
- Defence in depth: a missed filter still hits RLS; a wrong FK is impossible.
- 404 semantics prevent existence enumeration.
- Cheap for the expected tenant count.

## Consequences

| Positive | Negative |
| --- | --- |
| Simple operations | every query must carry the scope |
| Strong second line of defence | RLS testing and `SET LOCAL` discipline |
| Uniform backups | noisy-neighbour effects remain |

Session variable is set with `SET LOCAL` inside the transaction, which is compatible with transaction pooling. Background cross-tenant jobs run with a documented elevated role and are audited.

Rejected: database per tenant (operational cost, migration fan-out), schema per tenant (same), application-only filtering (single point of failure).

## Related

- [tenant-isolation-security](../10-security/tenant-isolation-security.md)
- [row-level-security](../06-database/row-level-security.md)
