# ADR-012: Render for backend services

## Status

Accepted — 2026-11-28.

## Context

Five long-running processes (three HTTP, two workers) need managed deploys, health checks, env-var secrets, custom domains and low operational overhead, with a free/low entry tier.

## Decision

Deploy each service to Render: web services for the three HTTP surfaces (Docker runtime, health check path), background workers for the orchestrator and maintenance. Deploys from `main`, one instance each in v1, custom domains for public services.

## Rationale

- Native background workers (no cron hacks for always-on loops).
- Health-check integration and deploy history with redeploy for rollback.
- Docker runtime keeps the Rust build reproducible.
- Blueprints make configuration reviewable (`sync: false` for secrets).

## Consequences

| Positive | Negative |
| --- | --- |
| Simple, reviewable infrastructure | free tier sleeps → cold starts |
| Worker support out of the box | no HTTP health check for workers (heartbeats instead) |
| Per-service scaling | no private networking on low tiers (HMAC over public HTTPS) |

Rejected: Fly.io (more control, more ops), Railway (comparable), ECS/Kubernetes (overkill), Vercel serverless (Rust workers and long-running loops do not fit).

## Related

- [render-backend-deployment](../12-deployment/render-backend-deployment.md)
- [service-to-service-security](../03-backend/service-to-service-security.md)
