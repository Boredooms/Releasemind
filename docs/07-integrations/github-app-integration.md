# GitHub App Integration

## Purpose

Define how ReleaseMind installs, authorises and uses a GitHub App to read repository and pull-request data.

## Scope

App configuration and API use. Webhooks in [github-webhooks](github-webhooks.md).

## Why an App, not a PAT

| Aspect | GitHub App | Personal access token |
| --- | --- | --- |
| Scope | selected repositories | often broad, personal |
| Identity | installation, survives staff changes | tied to a person |
| Permissions | granular, reviewable | coarse |
| Rate limit | per installation (higher) | per user |
| Revocation | uninstall from org | revoke token |

ReleaseMind uses a GitHub App exclusively ([ADR-008](../adr/adr-008-github-app.md)).

## Permissions requested (minimum)

| Permission | Level | Reason |
| --- | --- | --- |
| Metadata | read | repository discovery |
| Contents | read | commit data, file lists |
| Pull requests | read | PR metadata for change context |
| Checks / Commit statuses | read | CI result per commit (optional) |
| Actions (workflow runs) | read | `workflow_run` events |

No write permissions are requested. ReleaseMind never comments, merges or pushes in v1.

> **VERIFIED (docs review):** GitHub documents granular App permissions at <https://docs.github.com/en/apps/creating-github-apps>. Confirm the exact permission identifiers in the App settings UI when creating the app.

## Webhook subscription

Events: `pull_request`, `push`, `installation`, `installation_repositories`, `workflow_run`. A single webhook URL (`/webhooks/github`) with a generated secret.

## Credentials

| Item | Storage |
| --- | --- |
| App ID | `GITHUB_APP_ID` env |
| Private key (PEM) | `GITHUB_PRIVATE_KEY` env (multiline, base64-encoded to survive env handling) |
| Webhook secret | `GITHUB_WEBHOOK_SECRET` env |
| Installation id | `integrations.metadata.installation_id` |
| Installation token | requested on demand, cached ≤ 50 min in memory, never persisted |

## Authentication flow for API calls

```mermaid
sequenceDiagram
  participant S as Ingress/Control Plane
  participant GH as GitHub
  S->>S: sign JWT (RS256, iss=app_id, exp=+9min)
  S->>GH: POST /app/installations/{id}/access_tokens
  GH-->>S: token (expires in 1h)
  S->>GH: API call with token
  S->>S: cache token until exp-10min
```

JWT specifics: `iat = now - 60s`, `exp = now + 540s` (GitHub's maximum is 10 minutes). Token requests are single-flight per installation to avoid stampede.

## Installation flow

1. Admin clicks "Connect GitHub" → `GET /integrations/github/install-url` returns the App install URL with a signed `state` (org id + 10-minute expiry).
2. GitHub redirects to the App's setup URL → `/api/v1/integrations/github/callback?installation_id=…&state=…`.
3. Server verifies the state HMAC, stores the installation, and queues `sync_installation_repos`.
4. UI polls `GET /integrations/github` until the installation appears.

Uninstalling: GitHub sends `installation` with action `deleted`; the integration is marked `unreachable` and dependent projects show a banner.

## API calls used

| Purpose | Call |
| --- | --- |
| Read installation | `GET /app/installations/{id}` |
| List installation repositories | `GET /installation/repositories` |
| Read pull request | `GET /repos/{owner}/{repo}/pulls/{number}` |
| List PR files | `GET /repos/{owner}/{repo}/pulls/{number}/files` |
| Read commit | `GET /repos/{owner}/{repo}/commits/{sha}` |
| Compare range | `GET /repos/{owner}/{repo}/compare/{base}...{head}` |
| Read workflow run | `GET /repos/{owner}/{repo}/actions/runs/{id}` |

Paths follow GitHub's documented REST API (<https://docs.github.com/en/rest>). The adapter pins the API version header (`X-GitHub-Api-Version`) so a provider default change cannot alter behaviour silently.

## Rate limits

GitHub documents installation-based limits that scale with repository count and organisation size.

> **UNVERIFIED:** exact numeric limits per plan. ReleaseMind budgets 60 requests/minute/installation and backs off on 403/429 with `X-RateLimit-Reset`.

## Failure behaviour

| Failure | Handling |
| --- | --- |
| Installation revoked | status `unreachable`; releases continue with stored change data |
| Token request fails | retry 2×, then degrade analysis (`risk_source=manual`) |
| Secondary rate limit | exponential backoff honouring headers |
| Repository renamed | resolution by `repository_full_name` misses; `sync_installation_repos` repairs within an hour |

## Testing

- Fixture tests for PR/commit mapping.
- Installation flow tested with a dedicated test org (manual, documented in the runbook).
- Token caching test: two concurrent calls → one token request.

## Dependencies

[github-webhooks](github-webhooks.md).

## Acceptance criteria

- No write permission requested.
- Private key never logged (test asserts log redaction).
- Installation uninstall detected within one webhook delivery.

## Related documents

- [ADR-008](../adr/adr-008-github-app.md)
- [webhook-security](../10-security/webhook-security.md)
