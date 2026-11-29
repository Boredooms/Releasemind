# Tenant Isolation

## Purpose

Guarantee that no organisation can read or mutate another's data, across databases, caches, events, logs and provider credentials.

## Scope

Isolation mechanism per layer. Threat model in [tenant-isolation-security](../10-security/tenant-isolation-security.md).

## Model

Shared database, shared schema, mandatory tenant discriminator (`organization_id`), plus Postgres RLS as a backstop.

| Layer | Mechanism |
| --- | --- |
| Schema | `organization_id uuid NOT NULL REFERENCES organizations(id)` on every tenant table |
| Queries | Repository API requires `OrganizationScope` argument; no method without it |
| RLS | `SET LOCAL app.organization_id` per transaction; policies filter on it |
| Cache | Redis keys prefixed `rm:{env}:{organization_id}:…` |
| Events | Envelope carries `organization_id`; consumers validate against aggregate owner |
| Provider credentials | One credential set per integration row, encrypted with AAD = `integration_id` |
| Logs | `organization_id` as a field, never in message text; no payload dumps |
| Files/exports | Signed URLs scoped to one resource, 5 min expiry |

## Query pattern

```rust
// Illustrative
let release = releases::get(&mut tx, scope.org_id(), release_id).await?;
// get() contains: WHERE id = $1 AND organization_id = $2
```

`OrganizationScope` is constructed only from a verified membership, never from a header or body value.

## RLS usage

Two roles:

| Role | Use | RLS |
| --- | --- | --- |
| `releasemind_app` | all services | enforced |
| `releasemind_migrator` | migrations only | bypass (owner) |

Policies use `current_setting('app.organization_id', true)::uuid`. A transaction without the setting sees zero rows — fail-closed.

Workers that legitimately cross tenants (maintenance sweeps) use a controlled function that sets the setting per row inside its own transaction, or use `service_bypass` role restricted to specific tables (`outbox_events`, `background_jobs`).

## Cross-tenant invariants

| Invariant | Test |
| --- | --- |
| ID from another org returns 404 | 12-resource matrix |
| Event with mismatched `organization_id` is rejected | orchestrator unit test |
| Redis key collision impossible | key builder unit test |
| Integration secret cannot be decrypted with another integration's AAD | crypto test |
| Audit export contains only one org | integration test |

## Organisation switching

The frontend sends `X-Organization-Id`; the server:

1. Verifies JWT.
2. Loads membership for that org.
3. Binds `OrganizationScope` to the request context.
4. Rejects if header absent and user has > 1 org (`400 org.context_required`).

## Data deletion

Organisation deletion is a scheduled hard-delete job (30-day grace) that removes rows in FK order and purges Redis prefixes. Provider credentials are deleted immediately on request. See [data-retention](../06-database/data-retention.md).

## Dependencies

[authorization-flow](authorization-flow.md), [row-level-security](../06-database/row-level-security.md).

## Acceptance criteria

- No SQL string in `crates/persistence` lacks a tenant predicate for tenant tables (lint + review).
- RLS enabled on every tenant table; policy test suite passes.
- A pen-test scenario attempting cross-tenant access is included in [security-testing](../11-testing/security-testing.md).

## Related documents

- [ADR-015](../adr/adr-015-tenant-isolation-strategy.md)
- [data-privacy](../10-security/data-privacy.md)
