# Clerk Production Setup

## Purpose

Configure Clerk for production sign-in with the real domain.

## Scope

Clerk production instance.

## Steps

1. Create a **production instance** in Clerk (separate from development).
2. Add the production domain `releasemind.app` and configure DNS records Clerk requires (`clerk`, `accounts`, `clkmail` CNAMEs as shown in the dashboard).
3. Configure sign-in methods: email + password with verification, and Google if desired. Keep email as the baseline.
4. Set allowed redirect URLs: `https://releasemind.app/*` and the exact post-sign-in path (`/app`).
5. Copy the publishable key to Vercel (`VITE_CLERK_PUBLISHABLE_KEY`) and the issuer/JWKS URL to Render:
   - `CLERK_ISSUER=https://clerk.releasemind.app`
   - `CLERK_JWKS_URL=https://clerk.releasemind.app/.well-known/jwks.json`
6. Add the staging and preview origins if they should sign in (or use the development instance there).
7. Configure the JWT template (if custom claims are used) to include `email` and `org_id` if present; ReleaseMind uses `sub` plus its own membership table, so custom claims are optional.
8. Test: sign-up, sign-in, sign-out, session refresh, and an expired-session request returning 401 with a refresh.

## Common failures

| Symptom | Cause |
| --- | --- |
| Redirect loop after sign-in | redirect URL not allowlisted, or wrong instance keys |
| 401 on every API call | issuer/JWKS mismatch (dev keys with prod issuer) |
| "Domain not verified" | DNS records missing or propagating |
| No email received | Clerk email deliverability settings / spam |

## Security

- Publishable key is public by design; secret key is server-only and only needed for admin operations (not used in v1 flows).
- Sessions are httpOnly cookies managed by Clerk; the frontend never stores tokens in `localStorage`.
- MFA: enable for admin users at the Clerk account level (recommended, not enforced by the app).

## Acceptance criteria

- Production domain verified and signing in.
- API accepts production tokens (issuer match).
- Sign-out clears the session and protects routes.

## Related documents

- [clerk-integration](../07-integrations/clerk-integration.md)
- [authentication-security](../10-security/authentication-security.md)
