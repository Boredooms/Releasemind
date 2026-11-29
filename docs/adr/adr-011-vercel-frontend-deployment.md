# ADR-011: Vercel for frontend hosting

## Status

Accepted — 2026-11-28. Supersedes the brief's Cloudflare Pages mention.

## Context

The frontend is a static SPA bundle requiring global CDN delivery, preview deployments per PR, environment-scoped secrets, managed TLS and instant rollback.

## Decision

Deploy the Vite build to Vercel: one project, production + preview environments, SPA rewrite, security headers via `vercel.json`, preview deployments protected and noindexed.

## Rationale

- Zero-config Vite build with previews per commit.
- Instant rollback by promoting a previous deployment.
- Managed certificates and custom domains.
- Env vars scoped per environment; secrets never in the bundle.

## Consequences

| Positive | Negative |
| --- | --- |
| Fast previews and rollback | preview deployments need auth protection |
| Managed TLS + CDN | `VITE_` vars are public and require redeploy to change |
| Simple SPA hosting | no SSR (not needed) |

Rejected: Cloudflare Pages (equivalent; Vercel chosen for preview/rollback workflow), Netlify (comparable), self-managed static hosting (TLS/CDN burden).

## Related

- [vercel-frontend-deployment](../12-deployment/vercel-frontend-deployment.md)
- [ADR-002](adr-002-react-typescript-frontend.md)
