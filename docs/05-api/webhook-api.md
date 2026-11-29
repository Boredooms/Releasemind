# Webhook API

## Purpose

Specify inbound webhook endpoints: verification, payload handling, idempotency and responses.

## Scope

ReleaseMind receiving webhooks. Outbound notifications to customers are not in v1.

## Endpoints

| Method | Path | Host | Auth |
| --- | --- | --- | --- |
| POST | `/webhooks/github` | ingest.releasemind.app | HMAC `X-Hub-Signature-256` |
| POST | `/webhooks/flagsmith` | ingest.releasemind.app | `X-Flagsmith-Signature` (only if enabled) |

## GitHub

Request headers: `X-GitHub-Event`, `X-GitHub-Delivery`, `X-Hub-Signature-256`, `Content-Type: application/json`.

Verification:

```text
expected = "sha256=" + hex(hmac_sha256(GITHUB_WEBHOOK_SECRET, raw_body))
compare constant-time with header
```

Responses:

| Case | Status | Body |
| --- | --- | --- |
| Valid, processed | 202 | `{ "status": "accepted", "delivery_id": "…" }` |
| Valid, duplicate | 200 | `{ "status": "duplicate" }` |
| Valid, ignored event | 202 | `{ "status": "ignored", "event": "…" }` |
| Missing signature | 401 | `{ "error": { "code": "webhook.missing_signature" } }` |
| Bad signature | 403 | `{ "error": { "code": "webhook.invalid_signature" } }` |
| Malformed JSON (valid signature) | 400 | `{ "error": { "code": "webhook.invalid_payload" } }` |
| DB unavailable | 503 | retryable |

Processed events: `installation`, `installation_repositories`, `pull_request`, `push`, `workflow_run`. Others are acknowledged and recorded for auditing only.

Side effects (in one transaction): insert `webhook_deliveries`, normalise, insert `release_changes` when applicable, insert outbox event, enqueue enrichment job.

## Flagsmith webhooks

Disabled in v1 (polling and explicit refresh only). If enabled later: header `X-Flagsmith-Signature` with a shared secret, JSON body containing `event_type`, `feature`, `environment`. Documented here as planned, not implemented.

## Security

- Raw body read before parsing; HMAC over exact bytes.
- No DB access before verification.
- Body limit 5 MiB; JSON depth limit 20.
- Replay protection via delivery id uniqueness.
- Rate limits per [rate-limiting](rate-limiting.md).

## Testing

| Test | Expectation |
| --- | --- |
| Valid PR webhook | 202, one `release_changes` row |
| Same delivery twice | second 200 duplicate, no new rows |
| Tampered body | 403, zero rows |
| Unknown event | 202 ignored, delivery recorded |
| Signature of different secret | 403 |

## Dependencies

[github-app-integration](../07-integrations/github-app-integration.md).

## Acceptance criteria

- Forged requests never write data.
- Duplicate deliveries have no additional effect.
- Processing p95 ≤ 150 ms excluding enrichment.

## Related documents

- [github-webhooks](../07-integrations/github-webhooks.md)
- [webhook-security](../10-security/webhook-security.md)
