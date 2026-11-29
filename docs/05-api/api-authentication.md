# API Authentication

## Purpose

Specify exactly how each API surface authenticates a caller and what happens on failure.

## Scope

Authentication mechanics. Authorisation in [api-authorization](api-authorization.md).

## Surfaces

| Surface | Mechanism | Credential |
| --- | --- | --- |
| Management API | Clerk session JWT | `Authorization: Bearer <jwt>` |
| Telemetry ingest | API key | `Authorization: Bearer rm_tel_…` |
| Webhooks | provider signature | `X-Hub-Signature-256` |
| Health | none | — |
| Internal | HMAC | `X-Internal-*` headers |

A single route accepts exactly one mechanism; there is no fallback.

## JWT requirements

| Claim | Check |
| --- | --- |
| `iss` | equals `CLERK_ISSUER` |
| `sub` | present; maps to `users.external_id` |
| `exp` / `nbf` | valid with 30 s leeway |
| `azp` | in allowed origins |
| `org_id` | if present, must map to a membership |
| `sid` | recorded for session audit (not enforced) |

Signature: RS256 via JWKS at `CLERK_JWKS_URL`, cached 12 h, refresh on unknown `kid`.

`GET /api/v1/me` returns the resolved identity:

```json
{ "user": { "id": "…", "email": "e***@example.com", "name": "Maya Chen" },
  "organizations": [ { "id": "…", "name": "PayFlow Labs", "role": "release_manager", "permissions": ["release:read", "release:create"] } ],
  "active_organization_id": "…" }
```

## Organisation header

`X-Organization-Id` is required when the user belongs to more than one organisation. Rules:

| Case | Result |
| --- | --- |
| Header present, membership exists | bound to request |
| Header present, no membership | `404 resource.not_found` |
| Header absent, one org | that org used |
| Header absent, multiple orgs | `400 org.context_required` |

## API keys (telemetry)

Format: `rm_tel_<8-hex-prefix>_<32-byte base64url secret>`. Storage: SHA-256 hash + prefix + last-used timestamp.

| Check | Result |
| --- | --- |
| Prefix lookup miss | `401 telemetry.invalid_key` |
| Hash mismatch | `401 telemetry.invalid_key` |
| Revoked | `401 telemetry.key_revoked` |
| Project inactive | `403 telemetry.project_inactive` |
| Rate limited | `429` with `Retry-After` |

Keys never expire automatically; they must be revoked. Last-used updated at most once per minute per key.

## Webhooks

`X-Hub-Signature-256: sha256=<hex>` computed over the **raw body** with the app webhook secret; constant-time compare; missing header → `401`; mismatch → `403`. See [webhook-api](webhook-api.md).

## Internal

HMAC over method, path, timestamp and body hash, with `X-Internal-Timestamp` and `X-Internal-Service`; ±60 s window. See [service-to-service-security](../03-backend/service-to-service-security.md).

## Failure responses

| Code | HTTP | Notes |
| --- | --- | --- |
| `auth.missing_token` | 401 | `WWW-Authenticate: Bearer` |
| `auth.invalid_token` | 401 | malformed or bad signature |
| `auth.token_expired` | 401 | client should refresh |
| `auth.invalid_issuer` | 401 | configuration or forged token |
| `auth.invalid_authorized_party` | 401 | wrong origin |
| `auth.jwks_unavailable` | 503 | retryable |
| `org.context_required` | 400 | multi-org user |
| `telemetry.invalid_key` | 401 | ingest only |

## CORS

Allowed origins: `https://releasemind.app`, `https://staging.releasemind.app`, `http://127.0.0.1:5173` (local). Methods: GET, POST, PATCH, DELETE, OPTIONS. Headers: `Authorization`, `Content-Type`, `Idempotency-Key`, `X-Organization-Id`, `X-Request-Id`. `Access-Control-Allow-Credentials` is false (token in header, not cookie).

## Testing

- Token fixtures: valid, expired, wrong issuer, wrong kid, unsigned, alg `none`.
- Key fixtures: valid, revoked, wrong project, malformed.
- CORS preflight from an unlisted origin rejected.

## Dependencies

[authentication-flow](../02-architecture/authentication-flow.md).

## Acceptance criteria

- All failure codes above are reachable by test.
- JWKS outage yields 503, not 401.
- No route accepts both JWT and API key.

## Related documents

- [api-authorization](api-authorization.md)
- [authentication-security](../10-security/authentication-security.md)
