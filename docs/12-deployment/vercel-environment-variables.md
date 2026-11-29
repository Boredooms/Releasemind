# Vercel Environment Variables

## Purpose

List every frontend variable, its scope and its source.

## Scope

Vercel only. Backend variables in [render-environment-variables](render-environment-variables.md).

## Variables

| Name | Environments | Example | Source | Secret |
| --- | --- | --- | --- | --- |
| `VITE_API_BASE_URL` | all | `https://releasemind-api.onrender.com` | control-plane public URL; required in builds, `vite dev` alone falls back to `http://localhost:8080` | no |
| `VITE_CLERK_PUBLISHABLE_KEY` | all | `pk_live_…` / `pk_test_…` | Clerk dashboard → API keys | no (public by design) |
| `VITE_APP_ENV` | all | `production` / `staging` / `local` | manual | no |
| `VITE_INGRESS_BASE_URL` | all | `https://ingress.releasemind.app` | ingress public URL | no |
| `VITE_TELEMETRY_DOCS_URL` | optional | docs link | manual | no |
| `VITE_SENTRY_DSN` | optional (roadmap) | — | Sentry | no |

## Scopes

| Environment | API base | Clerk instance |
| --- | --- | --- |
| Production | production control-plane | production Clerk app |
| Preview | staging control-plane | Clerk development instance |
| Development | `http://127.0.0.1:8080` | Clerk development |

Preview deliberately points at staging: a preview deployment must never write to production data.

## Rules

1. Only `VITE_`-prefixed variables reach the browser; the prefix is Vite's contract.
2. Never place a secret in a `VITE_` variable — it is inlined into public JavaScript.
3. Changing a variable requires a redeploy.
4. Values are set in the Vercel dashboard (or `vercel env add`), never committed.
5. `VITE_APP_ENV` drives the environment banner; it must match the deployment target.

## Verification

- After deploy, `view-source` search for `pk_test_` must find nothing in production.
- A test asserts `VITE_APP_ENV` renders the expected banner text.

## Acceptance criteria

- Every variable documented with scope and source.
- No secret-shaped value in any `VITE_` variable.
- Preview points at staging.

## Related documents

- [vercel-frontend-deployment](vercel-frontend-deployment.md)
- [secret-management](../10-security/secret-management.md)
