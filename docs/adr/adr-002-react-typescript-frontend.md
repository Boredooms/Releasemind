# ADR-002: React + TypeScript + Vite frontend

## Status

Accepted — 2026-11-28.

## Context

The product is a dense operational console: tables, charts, status-driven UI, real-time-ish updates, 34 screens. It must be buildable by a small team and deployable to Vercel as static assets.

## Decision

React 18 + TypeScript + Vite, with Tailwind CSS, shadcn/ui, Radix primitives, TanStack Query, Zustand, React Hook Form + Zod, Recharts, Motion and Lucide.

## Rationale

- TanStack Query models server state and polling cleanly (no bespoke cache).
- shadcn provides owned source components with Radix accessibility.
- Zod schemas mirror API contracts and validate at the boundary.
- Vite produces a static bundle suitable for Vercel with SPA rewrites.
- Recharts covers the required chart set without a heavy custom layer.

## Consequences

| Positive | Negative |
| --- | --- |
| Large ecosystem, fast iteration | bundle size requires discipline |
| Accessible primitives by default | Radix + Tailwind theming needs care for the dark design |
| Typed contracts | generated types must be kept in sync (contract drift gate) |

Rejected: Next.js (SSR gives no benefit for an authenticated console, adds runtime complexity on Vercel), Svelte (smaller ecosystem for the component set), plain CSS (tokens and consistency harder).

## Related

- [frontend-architecture](../04-frontend/frontend-architecture.md)
- [ADR-011](adr-011-vercel-frontend-deployment.md)
