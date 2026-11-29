# Vercel Frontend Deployment

## Purpose

Step-by-step deployment of the React frontend to Vercel.

## Scope

Project creation, build settings, environments.

## Steps

1. **Create project** — Vercel → Add New → Project → import the repository.
2. **Root directory** — set `apps/web` (monorepo). Framework preset: Vite.
3. **Build settings** — Build command `bun run build`; Output `dist`; Install `bun install`. Enable the Bun runtime (Vercel detects `bun.lockb`).
4. **Environment variables** — add per environment ([vercel-environment-variables](vercel-environment-variables.md)).
5. **Deploy** — first deploy builds production; branch deploys create previews.
6. **Protection** — enable Deployment Protection for preview URLs (Vercel Authentication or password).
7. **Headers** — add the security headers and `X-Robots-Tag: noindex` for preview via `vercel.json`.
8. **Domain** — see [vercel-domain-and-https](vercel-domain-and-https.md).
9. **Verify** — open `/login`, sign in, load the Command Center against the staging API.

## Reference `vercel.json`

```json
{
  "buildCommand": "bun run build",
  "outputDirectory": "dist",
  "rewrites": [{ "source": "/(.*)", "destination": "/index.html" }],
  "headers": [
    { "source": "/(.*)", "headers": [
      { "key": "X-Content-Type-Options", "value": "nosniff" },
      { "key": "X-Frame-Options", "value": "DENY" },
      { "key": "Referrer-Policy", "value": "no-referrer" },
      { "key": "Strict-Transport-Security", "value": "max-age=31536000; includeSubDomains" }
    ]}
  ]
}
```

The SPA rewrite is required because routing is client-side.

## Build constraints

| Constraint | Value |
| --- | --- |
| Node version | 20.x (pin in `package.json` engines) |
| Build time | < 3 min target |
| Bundle | initial JS < 250 kB gzip |
| Env vars | `VITE_` prefixed only, inlined at build time |

A change to a `VITE_` variable requires a redeploy — it is compiled into the bundle. Documented because it surprises people.

## Failure modes

| Symptom | Cause |
| --- | --- |
| Blank page, rewrite loop | wrong output dir or missing rewrite |
| 401 everywhere | Clerk publishable key from the wrong instance |
| API calls to localhost | `VITE_API_BASE_URL` missing in that environment |
| Build fails on types | run `bun run typecheck` locally first |

## Acceptance criteria

- Preview and production both deploy from the same config.
- Preview protected and noindexed.
- Sign-in works on the production domain.

## Related documents

- [vercel-environment-variables](vercel-environment-variables.md)
- [ADR-011](../adr/adr-011-vercel-frontend-deployment.md)
