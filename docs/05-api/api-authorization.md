# API Authorization

## Purpose

Define the authoritative permission set, role matrix, resource scoping and error semantics for every API operation.

## Scope

API enforcement. Model rationale in [authorization-flow](../02-architecture/authorization-flow.md); UI mapping in [route-permissions](../04-frontend/route-permissions.md).

## Role hierarchy

`owner` ⊃ `admin` ⊃ `release_manager` ⊃ `developer`; `approver` is orthogonal (can decide approvals but not create releases); `viewer` is read-only.

Roles are **not** inherited automatically for privileged actions: `approver` does not get `release:create`.

## Permission matrix (authoritative)

| Permission | owner | admin | release_manager | approver | developer | viewer |
| --- | --- | --- | --- | --- | --- | --- |
| `org:read` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `org:update` | ✓ | ✓ | | | | |
| `org:delete` | ✓ | | | | | |
| `member:invite` | ✓ | ✓ | | | | |
| `member:update_role` | ✓ | ✓ | | | | |
| `member:remove` | ✓ | ✓ | | | | |
| `project:create` | ✓ | ✓ | | | | |
| `project:read` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `project:update` | ✓ | ✓ | | | | |
| `project:delete` | ✓ | ✓ | | | | |
| `integration:manage` | ✓ | ✓ | | | | |
| `apikey:manage` | ✓ | ✓ | | | | |
| `policy:manage` | ✓ | ✓ | | | | |
| `release:create` | ✓ | ✓ | ✓ | | | |
| `release:read` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `release:start` | ✓ | ✓ | ✓ | | | |
| `release:advance` | ✓ | ✓ | ✓ | | | |
| `release:pause` | ✓ | ✓ | ✓ | ✓ | | |
| `release:resume` | ✓ | ✓ | ✓ | ✓ | | |
| `release:rollback` | ✓ | ✓ | ✓ | | | |
| `release:kill` | ✓ | ✓ | | ✓ | | |
| `approval:request` | ✓ | ✓ | ✓ | | | |
| `approval:decide` | ✓ | ✓ | | ✓ | | |
| `audit:read` | ✓ | ✓ | ✓ | ✓ | | ✓ |

Note: `approval:decide` for `owner`/`admin` is subject to the self-approval rule.

## Endpoint → permission

| Endpoint group | Permission |
| --- | --- |
| `GET /me` | authenticated only |
| `POST /organizations` | authenticated |
| `PATCH /organizations/{id}` | `org:update` |
| `DELETE /organizations/{id}` | `org:delete` |
| `POST /organizations/{id}/invitations` | `member:invite` |
| `POST /projects` | `project:create` |
| `PATCH /projects/{id}/policy` | `policy:manage` |
| `POST /releases` | `release:create` |
| `POST /releases/{id}/start` | `release:start` |
| `POST /releases/{id}/advance` | `release:advance` |
| `POST /releases/{id}/pause` | `release:pause` |
| `POST /releases/{id}/rollback` | `release:rollback` |
| `POST /releases/{id}/verify-flags` | `release:advance` |
| `POST /approvals/{id}/approve` | `approval:decide` |
| `GET /audit-logs/export` | `audit:read` + org flag |
| `POST /telemetry/*` | API key (scope = project) |

## Resource rules

| Rule | Condition | Error |
| --- | --- | --- |
| Self-approval | actor == `approvals.requested_by` and `allow_self_approval = false` | `403 approval.self_approval_forbidden` |
| Last owner | demoting/removing the only owner | `409 org.last_owner` |
| Approval target | `target_percentage` must equal stage percentage at decision time | `409 approval.stage_mismatch` |
| Kill switch | reason ≥ 10 chars | `422 validation.failed` |
| Project restriction | org setting `restricted_projects` and actor not a project member | `404 project.not_found` |

## Scoping

Every query includes `organization_id`. `OrganizationScope` is constructed from the verified membership; handlers cannot accept it from input. Row-level security is the runtime backstop (see [row-level-security](../06-database/row-level-security.md)).

## Error semantics

| Situation | HTTP | Code |
| --- | --- | --- |
| No membership / wrong org | 404 | `resource.not_found` |
| Insufficient role | 403 | `authz.forbidden` (body includes `required_permission`) |
| Resource rule violated | 403 / 409 | specific code |
| Expired approval | 409 | `approval.expired` |

## Audit

Every authorised mutating call writes an audit row with `actor_id`, `actor_role`, `permission_used`. Authorisation failures of type 403 are logged (not audited) with `reason`.

## Testing

- Full role × endpoint matrix automated.
- Self-approval toggled both ways.
- Cross-tenant id substitution returns 404 for every resource type.

## Dependencies

[authorization-flow](../02-architecture/authorization-flow.md).

## Acceptance criteria

- Matrix in this document equals the server constant (parity test).
- No endpoint relies on client-side permission checks.
- 403 responses include the required permission.

## Related documents

- [api-errors](api-errors.md)
- [authorization-security](../10-security/authorization-security.md)
