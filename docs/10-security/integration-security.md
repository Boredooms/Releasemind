# Integration Security

## Purpose

Define security requirements for every external integration.

## Scope

Flagsmith, GitHub, Clerk, Resend, Better Stack, Supabase, Upstash.

## Requirements per integration

| Integration | Auth | Storage | Scope | Failure mode |
| --- | --- | --- | --- | --- |
| Flagsmith | org API token | env (demo) / DB ciphertext (customer) | one project per environment | block decisions, never assume |
| GitHub App | app id + private key (PEM) | Render env | installations per org | enrichment degraded, releases continue |
| Clerk | publishable (public) + secret (server) | env | one app per environment | 503 sign-in |
| Resend | API key | env | domain-verified sending | notifications queued then dropped |
| Better Stack | source token + heartbeat URLs | env | ingest only | observability gap, no product impact |
| Supabase | connection string | env | dedicated DB user per service? (v1: one user) | platform down |
| Upstash | token + URL over TLS | env | one database per environment | fallback to direct DB |

## Rules

1. Provider credentials are never sent to the browser.
2. Least privilege: the Flagsmith token is scoped to the demo project; the GitHub App requests only the permissions it needs (contents: read, metadata: read, pull_requests: read).
3. Every provider call is server-side, timed, and audited when it mutates state.
4. Provider base URLs come from configuration, never from user input (SSRF).
5. Failures are classified; a 401 from a provider disables the integration and notifies the owner rather than retrying forever.
6. Tokens are validated on save via a read-only probe; invalid tokens are rejected with a field error.

## GitHub App specifics

| Item | Value |
| --- | --- |
| Permissions | Contents: read, Metadata: read, Pull requests: read |
| Webhook events | `push`, `pull_request`, `release` |
| Installation tokens | 1 h TTL, cached ≤ 50 min, never persisted |
| JWT | RS256, 10 min TTL, `iat` backdated 60 s |

## Provider outage policy

| Provider | Behaviour |
| --- | --- |
| Flagsmith | pause and inform; breakers open; no writes |
| GitHub | releases proceed without change context; banner |
| Clerk | sign-in unavailable → 503 with status page link |
| Resend | approvals still work in-app; emails queued for one retry |
| Upstash | fall back to direct DB reads for rate limits |

## Testing

- Token validation rejects invalid credentials.
- No provider token in any response body (schema assertions).
- GitHub JWT expiry and installation-token cache tests.
- Base URL allowlist rejects a user-supplied host.

## Acceptance criteria

- Each integration has a documented scope.
- No credential reachable from the frontend.
- Outage behaviour documented and implemented.

## Related documents

- [integration-secret-management](../07-integrations/integration-secret-management.md)
- [api-security](api-security.md)
