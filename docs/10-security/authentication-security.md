# Authentication Security

## Purpose

Define the security properties required of authentication.

## Scope

JWT verification, API keys, sessions.

## Requirements

| ID | Requirement |
| --- | --- |
| AS-01 | Only RS256 accepted; `alg` header never trusted (`none` rejected) |
| AS-02 | Signature verified against JWKS fetched over TLS |
| AS-03 | `iss`, `azp`, `exp`, `nbf` validated with ≤ 30 s leeway |
| AS-04 | `sub` mapped to a local user; unknown subs provisioned once |
| AS-05 | JWKS cached 12 h, refresh on unknown `kid`, single-flight |
| AS-06 | No token in URLs, logs, or `localStorage` |
| AS-07 | API keys stored as SHA-256 hash + prefix; never plaintext |
| AS-08 | API keys project-scoped, revocable, rate-limited |
| AS-09 | Session expiry enforced server-side on every request |
| AS-10 | Membership removal effective on the next request |

## Failure handling

| Condition | Response |
| --- | --- |
| Expired token | 401 `auth.token_expired` (client refreshes once) |
| Wrong issuer | 401, logged without token contents |
| JWKS unavailable | 503, cached keys served ≤ 5 min |
| Unknown `kid` | forced JWKS refresh, one retry |

## Attack considerations

| Attack | Mitigation |
| --- | --- |
| Token replay | short expiry, no long-lived bearer |
| Algorithm confusion | explicit RS256 verification only |
| JWKS poisoning | HTTPS + configured issuer/JWKS host match |
| Key rotation surprise | unknown-kid refresh |
| Session fixation | Clerk-managed sessions |

## Logging

Auth failures are logged with `code`, `request_id`, and a hash of the token identifier — never the token. Repeated failures per IP feed the rate limiter.

## Testing

- `alg: none` rejected.
- Token signed by a different key rejected.
- Expired token rejected with the correct code.
- API key revocation effective immediately.
- Log redaction assertion.

## Dependencies

[authentication-flow](../02-architecture/authentication-flow.md).

## Acceptance criteria

- AS-01…AS-10 each have a test.
- No token appears in any log fixture.
- JWKS refresh stampede test passes.

## Related documents

- [api-authentication](../05-api/api-authentication.md)
- [threat-model](threat-model.md)
