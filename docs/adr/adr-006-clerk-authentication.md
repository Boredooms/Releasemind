# ADR-006: Clerk for authentication

## Status

Accepted — 2026-11-28.

## Context

The product needs sign-up/sign-in, session management, email verification, password reset and secure cookie sessions without building or operating an identity system. Authorisation is organisation-scoped and owned by our own membership table.

## Decision

Use Clerk for authentication only. ReleaseMind verifies Clerk JWTs (RS256, JWKS), maps `sub` to a local user, and resolves roles from `memberships`. No Clerk organisations are used for authorisation.

## Rationale

- Removes a large security surface (password storage, reset flows, MFA).
- Hosted UI plus SDKs for React.
- JWT verification is simple and cacheable.
- Keeping authorisation local means provider swap is contained.

## Consequences

| Positive | Negative |
| --- | --- |
| Fast, secure baseline | external dependency on sign-in |
| MFA available without work | per-MAU cost |
| Clear boundary: identity vs authorisation | two sources of identity truth to reconcile |

Mitigation for outages: 503 with a status message; no fallback auth. Outage of Clerk means no new sessions; existing JWT verification would still work while JWKS is cached (up to 12 h).

Rejected: Auth0 (comparable, Clerk chosen for DX), Supabase Auth (couples auth to the database provider), custom auth (unjustifiable risk).

## Related

- [clerk-integration](../07-integrations/clerk-integration.md)
- [authentication-security](../10-security/authentication-security.md)
