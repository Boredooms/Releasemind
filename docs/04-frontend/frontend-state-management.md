# Frontend State Management

## Purpose

Define where each kind of state lives, cache policies, invalidation rules and the anti-patterns to avoid.

## Scope

All client state. Architecture in [frontend-architecture](frontend-architecture.md).

## State categories

| Category | Owner | Examples |
| --- | --- | --- |
| Server state | TanStack Query | releases, approvals, telemetry, integrations |
| Session state | Clerk | user, session, token |
| Org context | Zustand + query | active org id, memberships |
| URL state | Router | filters, sort, tab, cursor |
| Form state | React Hook Form | create release, thresholds |
| Local UI state | component | dialog open, hover, expanded |
| Preferences | Zustand + localStorage | sidebar collapsed, table density, theme |

## Query keys

```ts
['me']
['org', orgId, 'members']
['projects', orgId]
['project', orgId, projectId]
['releases', orgId, { status, projectId, q, cursor }]
['release', orgId, releaseId]
['release', orgId, releaseId, 'timeline']
['release', orgId, releaseId, 'telemetry', range]
['decisions', orgId, { releaseId, status }]
['approvals', orgId, { status }]
['approval', orgId, approvalId]
['flags', orgId, projectId]
['segments', orgId, projectId]
['integrations', orgId]
['audit', orgId, filters]
```

Rules: include `orgId` in every key (prevents cross-org cache bleed after switching), and include the filter object for lists.

## Cache policy

| Query | staleTime | gcTime | refetch |
| --- | --- | --- | --- |
| `/me` | 60 s | 10 min | on focus |
| releases list | 15 s | 5 min | on focus |
| release detail | 10 s (3 s while `applying`) | 5 min | interval while applying |
| approvals | 15 s | 5 min | interval 60 s |
| telemetry | 30 s | 5 min | interval 30 s when visible |
| flags/segments | 60 s | 10 min | manual |
| audit | 30 s | 5 min | manual |

`refetchOnWindowFocus` disabled for telemetry (avoids janky jumps), enabled for lists.

## Invalidation map

| Mutation | Invalidate |
| --- | --- |
| create release | `['releases', orgId]`, `['project', …]` |
| analyze | `['release', orgId, id]` |
| start/advance/pause/resume/rollback | `['release', …]`, `['release', …, 'timeline']`, `['approvals', orgId]` |
| approve/reject | `['approval', …]`, `['approvals', orgId]`, `['release', …]` |
| connect/disconnect integration | `['integrations', orgId]`, `['projects', orgId]` |
| create/revoke API key | `['apiKeys', orgId]` |
| role change | `['me']`, `['org', orgId, 'members']` |

## Zustand stores

```ts
// uiStore
{ sidebarCollapsed: boolean; density: 'comfortable' | 'compact'; paletteOpen: boolean;
  toggleSidebar(): void; setDensity(d): void; openPalette(): void }
// orgStore
{ activeOrganizationId: string | null; setActiveOrg(id): void }
```

Rules: no server data in Zustand; no async logic; persist only preferences (`partialize`).

## Optimistic updates

Permitted only for: filter chips, row selection, approval decision follow-up state, sidebar. Everything else waits for the server. Implementation uses `onMutate` + `rollback` on error with a toast explaining the revert.

## Org switching

On switch: set `activeOrganizationId`, clear query cache (`queryClient.removeQueries()` for tenant keys), navigate to `/app`. The `X-Organization-Id` header is injected by the API client from the store, never from a route param alone.

## Anti-patterns

| Banned | Reason |
| --- | --- |
| Copying query data into Zustand | two sources of truth |
| `useEffect` fetching | bypasses cache and dedupe |
| Global loading boolean | hides which surface is loading |
| Cache keys without org id | cross-tenant leak |
| Manual polling without visibility check | wasted requests |

## Dependencies

[frontend-api-integration](frontend-api-integration.md).

## Acceptance criteria

- Cache key audit shows `orgId` everywhere.
- Org switch clears tenant caches (test).
- No `useEffect` data fetching outside the query client.

## Related documents

- [frontend-error-handling](frontend-error-handling.md)
