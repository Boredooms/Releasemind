# Vercel Domain and HTTPS

## Purpose

Define domain configuration and TLS expectations for the frontend.

## Scope

Vercel domains and DNS.

## Steps

1. Vercel → Project → Settings → Domains → add `releasemind.app` (apex) and `www.releasemind.app`.
2. Set the apex as primary; configure `www` to redirect to apex (308).
3. At the DNS provider: apex `A`/`ALIAS` to Vercel's target; `www` `CNAME` to `cname.vercel-dns.com`.
4. Wait for verification (usually minutes).
5. Confirm automatic certificate issuance and "Valid Configuration".
6. Enable HSTS after confirming HTTPS works on all subdomains used.

## Subdomains

| Host | Target |
| --- | --- |
| `releasemind.app` | Vercel (frontend) |
| `www.releasemind.app` | redirect to apex |
| `api.releasemind.app` | Render control-plane |
| `ingress.releasemind.app` | Render ingress |
| `telemetry.releasemind.app` | Render telemetry-engine |

The API hosts are **not** proxied through Vercel: they are Render custom domains with their own certificates. This keeps the API independent of the frontend deployment and avoids a rewrite layer.

## TLS

| Item | Value |
| --- | --- |
| Minimum version | TLS 1.2 |
| Certificate | managed, auto-renewed |
| HSTS | `max-age=31536000; includeSubDomains` |
| Mixed content | forbidden; all API calls use HTTPS |

HSTS preload is not enabled (would make a future domain change painful).

## Clerk domain

Clerk requires the production domain in its allowed origins and redirect URLs (`https://releasemind.app/*`). A mismatch produces a redirect loop after sign-in — documented in [clerk-production-setup](clerk-production-setup.md).

## Preview domains

Preview URLs (`*.vercel.app`) remain protected and noindexed; they must also be listed in Clerk's allowed origins if preview sign-in is required, or use the staging Clerk instance.

## Verification

- `curl -I https://releasemind.app` shows HSTS and a valid certificate.
- `http://` redirects to `https://`.
- Sign-in completes on the apex domain.

## Acceptance criteria

- Apex serves the app over valid TLS.
- `www` redirects.
- Clerk origins match exactly.

## Related documents

- [vercel-frontend-deployment](vercel-frontend-deployment.md)
- [secure-deployment](../10-security/secure-deployment.md)
