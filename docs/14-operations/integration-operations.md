# Integration Operations

## Purpose

Keep external integrations healthy: credentials, rate limits, webhooks and provider changes.

## Scope

Flagsmith, GitHub, Clerk, Resend, Better Stack.

## Health checklist

| Integration | Check | Cadence |
| --- | --- | --- |
| Flagsmith | token valid, one read succeeds, edge probe matches | daily (automated via deep health) |
| GitHub | recent deliveries 2xx, installation token issuance works | weekly |
| Clerk | sign-in succeeds, JWKS fetch works | daily |
| Resend | domain verified, recent deliveries not bounced | weekly |
| Better Stack | heartbeats received, monitors green | daily |

## Credential rotation

| Secret | Steps |
| --- | --- |
| Flagsmith token | create new token → update Render → restart orchestrator → revoke old |
| GitHub webhook secret | set new secret in GitHub and Render within the same minute (deliveries fail in between) |
| GitHub private key | generate new key, upload to GitHub App, update Render, remove old |
| Resend key | create new, update Render, revoke old |
| Clerk keys | rotate in Clerk dashboard, update Vercel + Render |

Each rotation is recorded with date and operator.

## Provider change management

Provider APIs change. Mitigations: adapters isolate paths, fixtures are dated, and the milestone checklist includes a live verification of Flagsmith shapes. When a provider deprecates a field, only the adapter and its fixture change.

## Rate limits

| Provider | Limit handling |
| --- | --- |
| Flagsmith | respect 429 + `Retry-After`; breaker |
| GitHub | installation tokens cached; conditional requests |
| Resend | 2 req/s default; queue with backoff |
| Clerk | JWKS cached 12 h |

## Email deliverability

Monitor bounces and complaints. A spike usually means a bad recipient list or a domain issue. Pause sending and investigate rather than continuing to send.

## Acceptance criteria

- Checklist executed on cadence.
- Every rotation recorded.
- No integration secret shared across environments.

## Related documents

- [integrations-overview](../07-integrations/integrations-overview.md)
- [integration-retry-strategy](../07-integrations/integration-retry-strategy.md)
