# Frontend Implementation Plan

## Purpose

Order UI work so that screens exist only when their data is trustworthy.

## Scope

Frontend only.

## Order

| Step | Work | Proof |
| --- | --- | --- |
| 1 | Vite + TS + Tailwind + tokens + fonts | tokens render, dark theme only |
| 2 | Primitives: Button, Input, Select, Badge, Card, Table, Dialog, Tabs, Tooltip | RTL tests + axe |
| 3 | App shell, sidebar, topbar, org switcher | responsive at 1280/1440/1920 |
| 4 | Clerk provider, route guards, permission hook | 401 → login; denied → 403 page |
| 5 | API client + generated types + error mapping | MSW contract tests |
| 6 | Command Center (health, active releases, alerts) | 4 states |
| 7 | Releases list + filters + create dialog | filters sync to URL |
| 8 | Release Detail (stages, guardrails, decisions, operations) | matches API |
| 9 | Approvals panel + decision flow | optimistic revert on 409 |
| 10 | Observatory (metrics charts, windows) | null/unknown rendering |
| 11 | Flags view, incidents, experiments, settings | states covered |
| 12 | Polish: skeletons, empty states, a11y pass | axe clean |

## Rules

- No colour/gradient outside semantic tokens.
- Server state via TanStack Query; Zustand for UI-only state.
- Every metric renders `—` for null and `Unknown` for unknown, never `0`.
- Charts always show threshold lines and sample counts.
- Forms: RHF + Zod, server errors mapped to fields where possible.

## Definition of done per screen

Loading/empty/error/unknown states, keyboard reachable, axe clean, RTL tests for the state machine of the screen.

## Traps

| Trap | Consequence |
| --- | --- |
| Building screens before types are generated | rework |
| Formatting numbers ad hoc | inconsistent evidence |
| Treating `unknown` as `healthy` | unsafe UX |
| Client-side permission checks only | security illusion |

## Acceptance criteria

- 34 screens reachable via the documented routes.
- No raw hex colours in components.
- All null/unknown states explicit.

## Related documents

- [frontend-architecture](../04-frontend/frontend-architecture.md)
- [component-library](../04-frontend/component-library.md)
