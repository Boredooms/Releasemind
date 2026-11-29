# Webhook Security

## Purpose

Define how inbound webhooks are authenticated and hardened.

## Scope

GitHub webhooks (v1). Flagsmith has no webhooks in v1.

## Verification sequence

```mermaid
flowchart LR
  A[Raw body] --> B[Size limit]
  B --> C[Extract signature headers]
  C --> D[HMAC-SHA256]
  D --> E[Constant-time compare]
  E --> F[Timestamp / delivery id]
  F --> G[Parse JSON]
  G --> H[Enqueue]
```

| Rule | Detail |
| --- | --- |
| Verify before parse | prevents parser exploitation on unauthenticated input |
| Constant-time compare | no early return |
| Body limits | 5 MiB webhook cap, 25 MiB global body limit |
| Delivery id | `X-GitHub-Delivery` used for dedupe |
| Timestamp | reject if skew > 5 min when a timestamp is present |
| Method | POST only; others 405 |
| Content type | `application/json` required |
| Response | 202 on accept, 401 on bad signature, 413 on oversize |

## Replay protection

Delivery id is inserted with a unique constraint in `webhook_deliveries` before processing. A duplicate delivery returns 202 with `duplicate: true` and no side effect. This is the primary replay defence; the timestamp check is secondary.

## Secret handling

The webhook secret is a Render env var, compared with the raw body. It is never logged; a mismatch logs only `signature_invalid` with delivery id.

## Failure isolation

Signature failures do not reveal why. Rate limiting applies per source IP and per installation; repeated failures alert (A11-style) because they may indicate an attack or a misconfigured secret.

## Outbound webhooks (future)

If ReleaseMind ever sends webhooks, it will sign with a per-organisation secret (`X-Releasemind-Signature: t=…,v1=…`), retry with backoff and expose delivery logs. Not in v1.

## Testing

- Tampered body → 401, no rows written.
- Missing signature → 401.
- Duplicate delivery id → 202 duplicate, single effect.
- Oversize body → 413.
- Wrong content type → 415.
- Clock-skewed timestamp → 401.

## Dependencies

[github-webhooks](../07-integrations/github-webhooks.md).

## Acceptance criteria

- Verification precedes parsing.
- Zero side effects on failure.
- Dedupe enforced in the database.

## Related documents

- [integration-security](integration-security.md)
- [threat-model](threat-model.md)
