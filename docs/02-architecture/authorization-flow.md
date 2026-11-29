# Authorization Flow

## Purpose

Define how a verified identity becomes a permitted action: permission model, evaluation order, resource scoping and failure semantics.

## Scope

RBAC plus resource-level checks. Authentication in [authentication-flow](authentication-flow.md). Matrices also appear in [api-authorization](../05-api/api-authorization.md).

## Model

Three-level check, evaluated in this order:

```mermaid
flowchart TD
  A[Authenticated sub] --> B[Membership in organisation]
  B --> C[Role has permission]
  C --> D[Resource belongs to organisation]
  D --> E[Resource-level rule e.g. self-approval, project visibility]
  E --> F[Allow]
```

Any failure → deny. Failure at B or D returns **404** (existence hiding); failure at C or E returns **403** with a machine code.

## Permission catalogue

| Permission | owner | admin | release_manager | approver | developer | viewer |
| --- | --- | --- | --- | --- | --- | --- |
| `org:read` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `org:update` | ✅ | ✅ | — | — | — | — |
| `org:delete` | ✅ | — | — | — | — | — |
| `member:invite` | ✅ | ✅ | — | — | — | — |
| `member:update_role` | ✅ | ✅ | — | — | — | — |
| `member:remove` | ✅ | ✅ | — | — | — | — |
| `project:create` | ✅ | ✅ | — | — | — | — |
| `project:read` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `project:update` | ✅ | ✅ | — | — | — | — |
| `project:delete` | ✅ | ✅ | — | — | — | — |
| `integration:manage` | ✅ | ✅ | — | — | — | — |
| `apikey:manage` | ✅ | ✅ | — | — | — | — |
| `release:create` | ✅ | ✅ | ✅ | — | — | — |
| `release:read` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `release:start` | ✅ | ✅ | ✅ | — | — | — |
| `release:advance` | ✅ | ✅ | ✅ | — | — | — |
| `release:pause` | ✅ | ✅ | ✅ | ✅ | — | — |
| `release:resume` | ✅ | ✅ | ✅ | ✅ | — | — |
| `release:rollback` | ✅ | ✅ | ✅ | — | — | — |
| `release:kill` | ✅ | ✅ | — | ✅ | — | — |
| `approval:request` | ✅ | ✅ | ✅ | — | — | — |
| `approval:decide` | ✅ | ✅ | — | ✅ | — | — |
| `policy:manage` | ✅ | ✅ | — | — | — | — |
| `audit:read` | ✅ | ✅ | ✅ | ✅ | — | ✅ |
| `telemetry:ingest` (API key) | n/a | n/a | n/a | n/a | n/a | n/a |

## Resource-level rules

| Rule | Detail | Error |
| --- | --- | --- |
| Self-approval | Requester cannot approve unless org setting `allow_self_approval = true` | `403 approval.self_approval_forbidden` |
| Last owner | Owner cannot be demoted/removed if last | `409 org.last_owner` |
| Project visibility | Viewer and developer see only projects they are members of if `projects.restricted = true` | `404 project.not_found` |
| Kill switch | Requires `release:kill` **and** reason ≥ 10 chars | `422 validation.failed` |
| Audit export | Requires `audit:read` + org setting `audit_export_enabled` | `403 audit.export_disabled` |

## Where checks live

| Check | Location | Enforcement |
| --- | --- | --- |
| Membership + role | `crates/auth::require_permission` extractor | compile-time requirement on handler signature |
| Resource scoping | repository functions require `organization_id` argument | type system (no unscoped queries) |
| Business rules | application service | unit tested per rule |
| Row-level defence | Postgres RLS policies on tenant tables | runtime backstop |

## Error semantics

| Case | Status | Code |
| --- | --- | --- |
| No token | 401 | `auth.missing_token` |
| Invalid token | 401 | `auth.invalid_token` |
| Not a member / wrong org | 404 | `resource.not_found` |
| Role lacks permission | 403 | `authz.forbidden` (body includes required permission) |
| Resource rule violated | 403/409 | specific code |

Never return 403 for a cross-tenant object request: that leaks existence. See [tenant-isolation-security](../10-security/tenant-isolation-security.md).

## Cache

Membership+role cached in-process for 30 s keyed by `(user_id, organization_id)`; invalidated on role change event via outbox consumer. Max staleness acceptable because destructive actions re-read the row inside the transaction.

## Dependencies

[tenant-isolation](tenant-isolation.md).

## Acceptance criteria

- Every permission in the catalogue has a test with allowed and denied role.
- No handler accepts `organization_id` from a request body.
- 404-vs-403 semantics verified by a cross-tenant test matrix.

## Related documents

- [row-level-security](../06-database/row-level-security.md)
- [route-permissions](../04-frontend/route-permissions.md)
- [authorization-security](../10-security/authorization-security.md)
