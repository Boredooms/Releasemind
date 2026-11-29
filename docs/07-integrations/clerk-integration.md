# Clerk Integration

## Purpose

Define how Clerk provides identity and how ReleaseMind verifies it, without delegating authorisation.

## Scope

Authentication integration. Authorisation in [authorization-flow](../02-architecture/authorization-flow.md).

## Division of responsibility

| Concern | Clerk | ReleaseMind |
| --- | --- | --- |
| Credentials, MFA, OAuth | ✅ | never sees passwords |
| Session issuance | ✅ | verifies JWT |
| User profile (email, name, avatar) | ✅ source | mirrors into `users` |
| Organisation records | optional mirror | ✅ `organizations` authoritative for roles |
| Roles | advisory claims | ✅ `memberships.role` authoritative |
| Authorisation decisions | — | ✅ |

## Configuration

| Setting | Value |
| --- | --- |
| Application | one per environment (dev, staging, production) |
| Sign-in methods | email + password, GitHub OAuth, Google OAuth |
| Session lifetime | Clerk-managed; ReleaseMind assumes short-lived JWTs |
| Allowed origins | Vercel domain(s) + localhost for dev |
| JWT template | default; optional custom claims `org_id`, `org_role` if Clerk organisations are enabled |

Environment variables:

| Variable | Where |
| --- | --- |
| `VITE_CLERK_PUBLISHABLE_KEY` | frontend build (public) |
| `CLERK_ISSUER` | backend |
| `CLERK_JWKS_URL` | backend |
| `CLERK_SECRET_KEY` | backend (only if we call the Clerk Backend API; not required for JWT verification) |

## Verification (backend)

Documented in [api-authentication](../05-api/api-authentication.md): RS256 against JWKS, `iss`, `azp`, `exp`, `nbf`, `sub`. JWKS cached 12 h with single-flight refresh on unknown `kid`.

## User provisioning

On first authenticated request:

1. `sub` not found → insert `users` with `external_id = sub`, email/name from claims (or fetch profile if absent).
2. Known user → update `last_seen_at` (throttled to once per 5 minutes).
3. Never trust client-supplied profile fields.

Clerk webhooks (optional, roadmap): `user.updated`, `user.deleted` to keep email changes in sync. In v1, profile refresh happens on `/me` (read-through) — documented as a limitation.

## Organisation strategy

Two supported modes:

| Mode | Configuration | Behaviour |
| --- | --- | --- |
| `local` (default) | Clerk orgs unused | ReleaseMind organisations created in-app; `clerk_organization_id` null |
| `clerk_orgs` | Clerk organisations enabled | On first login, map `org_id` claim → `organizations.clerk_organization_id`; create locally on first sight |

In both modes, roles live in `memberships`. Clerk roles, if present, are recorded in audit as advisory and ignored for authorisation. This prevents a Clerk admin from silently gaining release-approval rights.

## Frontend usage

`ClerkProvider` wraps the app; `getToken()` supplies the bearer token per request. Protected routes use a guard that waits for `isLoaded` before rendering, to avoid a flash of the login page.

## Production checklist

- Production Clerk instance (not the development instance).
- Custom domain configured for Clerk's hosted pages (or embedded components on our domain).
- Allowed origins restricted to production + staging + localhost.
- Email deliverability configured (Clerk sends verification emails; ensure the sending domain is verified if custom SMTP is used).
- Session duration reviewed against security policy.
- Sign-out returns to `/login` and clears query cache.

> **UNVERIFIED:** plan limits (monthly retained users, seats) change; confirm at <https://clerk.com/pricing> before deployment. ReleaseMind does not depend on a specific tier.

## Failure handling

| Failure | Behaviour |
| --- | --- |
| JWKS unreachable | serve cached keys ≤ 5 min, then 503 on auth-required routes |
| Clerk outage | existing sessions valid until token expiry; new sign-ins fail with a clear message |
| Org claim mismatch | `403 org.not_member`; user sees org switcher |
| Deleted Clerk user with active session | session expires naturally; membership removal is the operator action |

## Testing

| Test | Expectation |
| --- | --- |
| Valid token | 200 |
| Expired token | 401 `auth.token_expired` |
| Token from another Clerk instance | 401 `auth.invalid_issuer` |
| JWKS 500 | 503, cached keys used |
| User with no membership | 404 on org-scoped routes |

## Dependencies

[authentication-flow](../02-architecture/authentication-flow.md).

## Acceptance criteria

- No authorisation decision depends on a Clerk role.
- JWKS cached with single-flight refresh.
- Production uses a separate Clerk instance from development.

## Related documents

- [ADR-006](../adr/adr-006-clerk-authentication.md)
- [clerk-production-setup](../12-deployment/clerk-production-setup.md)
