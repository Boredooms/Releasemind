# Route Permissions

## Purpose

Map every route to the minimum permission, the visible-level behaviour for insufficient roles, and the API endpoints each route calls.

## Scope

Client-side gating. Server enforcement is authoritative: [api-authorization](../05-api/api-authorization.md).

## Matrix

| Route | Permission | owner | admin | release_manager | approver | developer | viewer |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `/app` | `project:read` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `/app/projects` | `project:read` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `/app/projects/:id` | `project:read` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `/app/releases` | `release:read` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `/app/releases/new` | `release:create` | ✅ | ✅ | ✅ | — | — | — |
| `/app/releases/:id` | `release:read` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `/app/releases/:id/timeline` | `release:read` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `/app/flagsmith` | `project:read` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `/app/flagsmith/rollout/:id` | `release:advance` (view) / `policy:manage` (edit) | ✅ | ✅ | view | view | — | — |
| `/app/observatory` | `release:read` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `/app/decisions` | `release:read` | ✅ | ✅ | ✅ | ✅ | — | ✅ |
| `/app/approvals` | `release:read` | ✅ | ✅ | ✅ | ✅ | — | ✅ |
| `/app/experiments` | `release:read` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `/app/incidents` | `release:read` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `/app/autopsy/:id` | `audit:read` | ✅ | ✅ | ✅ | ✅ | — | ✅ |
| `/app/memory` | `release:read` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `/app/integrations` | `integration:manage` | ✅ | ✅ | — | — | — | — |
| `/app/team` | `member:invite` | ✅ | ✅ | — | — | — | — |
| `/app/team/roles` | `org:read` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `/app/settings/api-keys` | `apikey:manage` | ✅ | ✅ | — | — | — | — |
| `/app/audit` | `audit:read` | ✅ | ✅ | ✅ | ✅ | — | ✅ |
| `/app/settings` | `org:read` | ✅ | ✅ | read | read | read | read |

## Behaviour for insufficient roles

Never hide a route silently. Two patterns:

1. **Nav item hidden** when the role will never have access (e.g. viewer never sees Integrations). Hiding is allowed only when the route is purely administrative and not referenced elsewhere.
2. **Route visible, action disabled** when the page has value read-only (releases, approvals). The disabled control states the required permission: "Requires `approval:decide` — ask an admin for the Approver role."

Direct navigation to a forbidden route renders a `403` panel with: the route name, required permission, current role, and an "Ask an admin" copyable message.

## Action-level gating

| Action | Permission | Where |
| --- | --- | --- |
| Create release | `release:create` | release list header |
| Start / advance | `release:start` / `release:advance` | release detail action bar |
| Pause / resume | `release:pause` / `release:resume` | release detail |
| Rollback | `release:rollback` | release detail, decision center |
| Kill switch | `release:kill` | release detail overflow |
| Approve / reject | `approval:decide` | approval detail |
| Edit policy | `policy:manage` | rollout configuration |
| Connect integration | `integration:manage` | integrations |
| Create API key | `apikey:manage` | api keys |

## Caching

Permissions come from `/me` (`{ user, organizations: [{ id, role, permissions[] }] }`), cached by TanStack Query with `staleTime: 60_000`. On `403` from any mutation, invalidate `/me` and refetch — the role may have changed.

## Dependencies

[authorization-flow](../02-architecture/authorization-flow.md).

## Acceptance criteria

- Every route in [navigation-and-routing](navigation-and-routing.md) appears in the matrix.
- A test iterates roles × routes asserting render-or-403.
- Server still rejects even if the client is bypassed (API tests).

## Related documents

- [api-authorization](../05-api/api-authorization.md)
- [team and roles screen](screens/settings.md)
