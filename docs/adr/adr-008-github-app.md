# ADR-008: GitHub App rather than OAuth app or PATs

## Status

Accepted — 2026-11-28.

## Context

ReleaseMind enriches releases with change context (commits, PRs) and needs repository access per organisation without asking users for personal tokens.

## Decision

Use a single GitHub App with fine-grained, read-only permissions (Contents: read, Metadata: read, Pull requests: read) installed per organisation. Authenticate with a short-lived app JWT (RS256, ≤ 10 min) to mint installation tokens (1 h, cached ≤ 50 min). Verify webhooks with HMAC over the raw body.

## Rationale

- Installation-scoped access: a customer grants only their repos.
- Short-lived tokens limit blast radius.
- No personal token storage; survives staff changes.
- Webhooks give push/PR events without polling.

## Consequences

| Positive | Negative |
| --- | --- |
| Least privilege by design | app installation is an extra onboarding step |
| No user tokens stored | private key is a high-value secret to protect |
| Webhook-driven enrichment | delivery debugging requires GitHub's UI |

Rejected: OAuth app with user tokens (broad scope, tied to a person), PATs (worst: long-lived, personal), public API polling (rate limits, no private repos).

## Related

- [github-app-integration](../07-integrations/github-app-integration.md)
- [github-webhooks](../07-integrations/github-webhooks.md)
