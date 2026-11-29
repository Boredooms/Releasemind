# Navigation and Routing

## Purpose

Define the complete route tree, URL conventions, guards, deep-link behaviour and navigation hierarchy.

## Scope

Frontend routing. API routes are in [05-api](../05-api/api-overview.md). Permission detail in [route-permissions](route-permissions.md).

## Route tree

```text
/                                  → redirect /app
/login                             → public
/register                          → public
/forgot-password                   → public
/accept-invitation?token=…         → public (validates token)
/app                               → Command Center (redirect if no org)
/app/organizations                 → org list / switcher
/app/projects                      → project list
/app/projects/:projectId           → project overview
/app/releases                      → release list (search params: status, project, q)
/app/releases/new                  → create release wizard
/app/releases/:releaseId           → release detail
/app/releases/:releaseId/timeline  → full timeline
/app/flagsmith                     → control center
/app/flagsmith/features            → feature inventory
/app/flagsmith/features/:featureKey→ feature detail
/app/flagsmith/segments            → segment list
/app/flagsmith/segments/:segmentId → segment targeting
/app/flagsmith/rollout/:releaseId  → rollout configuration
/app/observatory                   → observatory index
/app/observatory/:releaseId        → telemetry detail
/app/decisions                     → decision center
/app/approvals                     → approval queue
/app/approvals/:approvalId         → approval detail
/app/experiments                   → experiment lab
/app/experiments/:experimentId     → experiment detail
/app/incidents                     → incident list
/app/incidents/:incidentId         → incident detail
/app/autopsy/:releaseId            → release autopsy
/app/memory                        → release memory
/app/integrations                  → integration management
/app/integrations/github           → github connection
/app/integrations/flagsmith        → flagsmith connection
/app/team                          → team management
/app/team/roles                    → roles and permissions
/app/settings/api-keys             → api keys
/app/audit                         → audit logs
/app/settings                      → organisation settings
/app/settings/profile              → user settings
/403 /404 /500                     → error pages
```

## URL conventions

- Resource ids are UUIDs; readable slugs are optional additional segments (`/app/releases/:releaseId` only).
- Filters, sort, tab and pagination live in search params: `?status=paused&sort=-created_at&cursor=…`.
- `?tab=evidence` for detail sub-views; deep-linkable and restorable.
- No sidebar state in the URL (persisted locally).

## Navigation hierarchy

```mermaid
flowchart TD
  Root[/app] --> Operate
  Root --> Control
  Root --> Learn
  Root --> Admin
  Operate --> CC[Command Center]
  Operate --> Rel[Releases]
  Operate --> Obs[Observatory]
  Operate --> Dec[Decisions]
  Control --> FS[Flagsmith]
  Control --> Exp[Experiments]
  Learn --> Inc[Incidents]
  Learn --> Aut[Autopsy]
  Learn --> Mem[Memory]
  Admin --> Int[Integrations]
  Admin --> Team[Team]
  Admin --> Aud[Audit]
  Admin --> Set[Settings]
```

## Guards

Evaluated in order on every navigation:

1. **Auth guard** — no Clerk session → `/login?redirect=<path>`.
2. **Org guard** — no active organisation → `/app/organizations` (onboarding if none exist).
3. **Membership guard** — org id from route/header not in memberships → `/403`.
4. **Route permission guard** — role lacks the route's permission → `/403?required=<permission>`.
5. **Feature flag guard** — route gated by a ReleaseMind flag (e.g. `releasemind_experiments`) and flag off → `/404` with a "not enabled" note.

Guards run in a router `beforeLoad` hook using cached `/me` data; a 403 from the API on data fetch renders the route-level permission state rather than redirecting.

## Breadcrumbs

Derived from a route metadata map: `{ crumb: "Releases", parent: "/app/releases" }`. Detail routes resolve their label from cached query data; if absent, they show the id prefix.

## Deep linking

| Link type | Behaviour |
| --- | --- |
| Release | opens detail with stage rail position preserved |
| Approval | opens detail drawer over the approvals queue when arriving from a list |
| Event | scrolls timeline to event, highlights for 2 s |
| Feature | opens feature detail with environment preselected |
| Notification email | same-origin deep link; on expired session, login then redirect |

## 404 and unknown routes

Unknown nested routes render `/404` inside the shell with a "Back to Command Center" action. Unknown ids render a resource-level not-found panel, keeping navigation intact.

## Dependencies

[route-permissions](route-permissions.md), [application-shell](application-shell.md).

## Acceptance criteria

- Every route in the tree exists with a guard and a lazy chunk where chart-heavy.
- Direct navigation to any authenticated route after login lands on the intended page.
- Search-param state survives reload and back/forward.

## Related documents

- [screens overview index](screens/command-center.md)
- [open-questions](../15-implementation/open-questions.md) (router choice)
