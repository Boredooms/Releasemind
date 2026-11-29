# Authentication Flow

## Purpose

Specify how identity is established, verified, propagated and revoked across the web app, API services and background workers.

## Scope

Authentication only. Authorisation is [authorization-flow](authorization-flow.md). Provider setup is [clerk-integration](../07-integrations/clerk-integration.md).

## Actors and tokens

| Token | Issued by | Used by | Lifetime | Verified where |
| --- | --- | --- | --- | --- |
| Session JWT | Clerk | Browser → Control Plane | Clerk session (short-lived) + refresh | control-plane, telemetry-engine (API-key routes excepted) |
| API key (`rm_tel_…`) | ReleaseMind | Customer app → Telemetry | until revoked | telemetry-engine |
| Internal HMAC | ReleaseMind | service → service | per-request (timestamp) | receiving service |
| Webhook signature | GitHub | GitHub → Ingress | per-request | integration-ingress |

## Login sequence

```mermaid
sequenceDiagram
  participant U as User
  participant W as Web app
  participant C as Clerk
  participant A as Control Plane
  U->>W: open /login
  W->>C: Clerk components / redirect
  C-->>W: session + JWT
  W->>A: GET /api/v1/me (Bearer JWT)
  A->>C: GET JWKS (cached)
  A->>A: verify signature, iss, azp, exp, nbf
  A->>A: upsert users by sub
  A->>A: load memberships
  A-->>W: user + organisations + roles
```

## JWT verification requirements

| Check | Rule | Failure code |
| --- | --- | --- |
| Signature | RS256 against JWKS `kid` | `auth.invalid_signature` |
| `iss` | equals `CLERK_ISSUER` | `auth.invalid_issuer` |
| `azp` | allowed origin list | `auth.invalid_authorized_party` |
| `exp` / `nbf` | with 30 s leeway | `auth.token_expired` |
| `sub` | present, non-empty | `auth.invalid_token` |
| Clock skew | > 60 s → reject | `auth.clock_skew` |

JWKS caching: 12 h TTL, refresh on unknown `kid`, single-flight refresh to avoid stampede, 3 s timeout, stale-while-error for up to 5 min then `503 auth.jwks_unavailable`.

## Session propagation

- The browser never talks to a backend other than the Control Plane, except telemetry ingest via API key.
- Workers have no user session; they act as `actor_type = system` and record `causation_id`.
- Long-running operations carry the initiating `actor` in the event envelope, not a live token.

## Organisation context

Clerk organisation membership is a **claim**, not the authority:

1. If a JWT carries `org_id`, ReleaseMind checks a local membership for `(user.sub, organization_id)` mapped from `organizations.clerk_organization_id`.
2. If no local membership exists → `403 org.not_member`.
3. If the user belongs to multiple orgs, the frontend selects an active org, sent as `X-Organization-Id`; the server validates membership for that header on every request.

## Revocation

| Event | Effect |
| --- | --- |
| Clerk session ended | JWT verification fails at expiry; no server-side denylist needed for short-lived tokens |
| Member removed locally | Membership check fails immediately on next request |
| API key revoked | `api_keys.revoked_at` set; ingest rejects with `401 telemetry.key_revoked` within one request |
| Integration disconnected | Orchestrator refuses provider calls for that project |

## Public and semi-public routes

| Route | Auth |
| --- | --- |
| `/health/live`, `/health/ready` | none |
| `/webhooks/github` | HMAC signature |
| `/api/v1/telemetry/*` | API key |
| `/api/v1/*` others | JWT |

## Failure UX

| Code | UI behaviour |
| --- | --- |
| `auth.token_expired` | Silent refresh, retry once, then redirect `/login?reason=session_expired` |
| `auth.jwks_unavailable` | Banner "Authentication temporarily unavailable" + retry |
| `403 org.not_member` | Org switcher with explanation |

## Dependencies

[clerk-integration](../07-integrations/clerk-integration.md).

## Acceptance criteria

- Verification is tested with expired, wrong-issuer, wrong-kid and unsigned tokens.
- JWKS stampede test shows ≤ 1 upstream fetch per 100 concurrent requests.
- Removing a membership blocks the next request.

## Related documents

- [authorization-flow](authorization-flow.md)
- [authentication-security](../10-security/authentication-security.md)
- [api-authentication](../05-api/api-authentication.md)
