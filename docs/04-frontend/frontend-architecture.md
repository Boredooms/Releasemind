# Frontend Architecture

## Purpose

Define the web application's structure, rendering model, data layer, routing decisions and build output.

## Scope

`apps/web`. Visual specification in [frontend-design](frontend-design.md); routes in [navigation-and-routing](navigation-and-routing.md).

## Rendering model

Single-page application, client-rendered, built by Vite, hosted as static assets on Vercel. No SSR in v1: the product is authenticated, dense and interactive; SEO is irrelevant and SSR would add a runtime the backend does not have.

Consequences accepted:

- Auth gate is client-side; the API remains the authority.
- Initial payload must stay small (route-level code splitting).
- Deep links require SPA rewrite (see [vercel-frontend-deployment](../12-deployment/vercel-frontend-deployment.md)).

## Directory structure

```text
apps/web/src/
  app/            # router, providers, error boundaries
  routes/         # route modules (one folder per screen area)
  components/
    ui/           # shadcn/ui primitives (generated, styled by tokens)
    layout/       # shell, sidebar, topbar, breadcrumbs
    release/      # domain components (stage rail, guardrail table)
    charts/       # Recharts wrappers with token-driven theming
    tables/       # DataTable, column helpers
  features/       # domain logic per area (releases, approvals, flagsmith)
    releases/api/ hooks/ schemas/ components/
  lib/            # api client, query client, formatters, permissions
  stores/         # Zustand UI-only stores
  styles/         # tailwind entry, tokens.css
  types/          # generated API types
```

Rule: `features/*` may import from `lib` and `components/ui`; it may not import another feature's internals. Cross-feature composition happens in `routes`.

## Stack decisions

| Concern | Choice | Rationale |
| --- | --- | --- |
| Router | **TanStack Router** (recommended) | Type-safe routes and search params, file-based generation, better fit for typed API IDs; React Router acceptable fallback (see [open-questions](../15-implementation/open-questions.md)) |
| Server state | TanStack Query v5 | caching, retries, invalidation, optimistic updates |
| Client state | Zustand, minimal | org switcher, command palette, table preferences |
| Forms | React Hook Form + Zod | validation parity with server rules |
| Charts | Recharts | composable, accessible enough, token-themeable |
| Animation | Motion | restrained, interruptible transitions |
| Icons | Lucide | consistent stroke weight |
| Styling | Tailwind + CSS variables | token-driven, no runtime CSS-in-JS |
| Components | shadcn/ui + Radix primitives | accessible behaviour with full visual control |

## Data layer

```mermaid
flowchart LR
  C[Component] --> H[Feature hook]
  H --> Q[TanStack Query]
  Q --> A[API client]
  A -->|fetch + JWT| API[Control Plane]
  Q --> C
```

- One `apiClient` with typed methods generated from OpenAPI (`types/api.d.ts`).
- Auth token injected per request from Clerk's `getToken()`.
- Retries: query 2 (429/5xx only), mutation 0 (user retries explicitly).
- Cache keys: `['releases', orgId, filters]`, `['release', orgId, releaseId]`, `['approvals', orgId]`.
- Invalidate on mutation success: the returned resource key + affected lists.

## Providers (app root)

`ClerkProvider` → `QueryClientProvider` → `ThemeProvider` (dark default) → `OrgProvider` → `RouterProvider` → `Toaster`.

## Error containment

- Route-level `errorComponent` with a recovery action.
- Global `ErrorBoundary` for render failures.
- Query errors render in-place panels, not full-page.

## Performance budget

| Metric | Budget |
| --- | --- |
| Initial JS (gzip) | ≤ 250 KB |
| Route chunk | ≤ 120 KB |
| LCP on 4G | ≤ 2.5 s |
| Chart render with 500 points | ≤ 100 ms |
| Table with 200 rows | ≤ 150 ms |

Route-level `lazy()` for Observatory, Experiments, Autopsy (chart-heavy).

## Accessibility baseline

Skip link, focus-visible rings, semantic landmarks, `aria-live` for async state changes, full keyboard operation of the stage rail and dialogs. Detail in [accessibility](accessibility.md).

## Dependencies

[frontend-design](frontend-design.md), [api-overview](../05-api/api-overview.md).

## Acceptance criteria

- No feature imports another feature's internals (lint rule).
- Bundle budget enforced in CI.
- Every route has loading, error and permission states.

## Related documents

- [navigation-and-routing](navigation-and-routing.md)
- [frontend-state-management](frontend-state-management.md)
- [ADR-002](../adr/adr-002-react-typescript-frontend.md)
