# Secure Deployment

## Purpose

Define the security baseline for deployed environments.

## Scope

Vercel, Render, Supabase, Upstash configuration relevant to security.

## Baseline

| Area | Requirement |
| --- | --- |
| TLS | enforced everywhere; HTTP redirects to HTTPS |
| Headers | HSTS (1 year, includeSubDomains), `nosniff`, `DENY`, `no-referrer`, CSP for the frontend |
| Cookies | Clerk session cookies `Secure`, `SameSite=Lax`, `HttpOnly` where applicable |
| Env separation | distinct Clerk app, Flagsmith project, DB, Redis per environment |
| Least privilege DB | service user without superuser/createdb; migrations use a separate role |
| Network | public services only where necessary; DB reachable only via provider network/TLS |
| Logging | no request bodies; access logs retained per provider |
| Backups | enabled; restore tested ([backup-and-restore](../12-deployment/backup-and-restore.md)) |
| Health endpoints | unauthenticated but minimal (no version, no env detail beyond `APP_ENV`) |
| Debug endpoints | none in production; `/health/deep` limited to dependency booleans |
| Error pages | generic; no stack traces |
| Admin surface | no separate admin app in v1 |

## Frontend CSP (initial)

```text
default-src 'self';
script-src 'self' https://clerk.releasemind.app;
style-src 'self' 'unsafe-inline';
img-src 'self' data: https:;
connect-src 'self' https://api.releasemind.app https://clerk.releasemind.app;
frame-src https://clerk.releasemind.app;
```

`unsafe-inline` for styles is required by the current Tailwind runtime setup; a nonce-based policy is a roadmap item. Documented as a known weakness rather than hidden.

## Render specifics

- Health check path set per service.
- Auto-deploy from `main` only after CI passes.
- Secrets as env vars, never in `render.yaml` values.
- One instance for the demo; autoscaling configured but not enabled.

## Vercel specifics

- Environment variables scoped per environment; no production values in preview.
- Deployment protection for preview URLs (password or Vercel auth).
- Domain with managed TLS.

## Verification checklist

- [ ] Headers verified with a response dump.
- [ ] CSP present and not blocking sign-in.
- [ ] Preview deployment not publicly indexable (`X-Robots-Tag: noindex`).
- [ ] No secret in the built bundle (`grep` for prefixes).
- [ ] Health endpoints return no sensitive data.

## Acceptance criteria

- Checklist completed before first production deploy and after any config change.
- Known weaknesses documented (CSP style inline).

## Related documents

- [environment-strategy](../12-deployment/environment-strategy.md)
- [production-readiness-checklist](../12-deployment/production-readiness-checklist.md)
