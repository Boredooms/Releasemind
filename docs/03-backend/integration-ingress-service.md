# Integration Ingress Service

## Purpose

Specify the webhook receiver: signature verification, replay protection, normalisation and event emission.

## Scope

`services/integration-ingress`. Provider contracts in [github-webhooks](../07-integrations/github-webhooks.md).

## Responsibility

Receive external events, prove they are authentic, persist them exactly once, normalise them, and emit internal events. It performs no business decisions and mutates no release state.

## Routes

| Route | Auth | Body limit |
| --- | --- | --- |
| `POST /webhooks/github` | `X-Hub-Signature-256` HMAC | 5 MiB |
| `POST /webhooks/flagsmith` | shared secret header (if enabled) | 1 MiB |
| `GET /health/live`, `/health/ready` | none | — |

## Verification order (critical)

```mermaid
flowchart TD
  A[Read raw body] --> B{Signature header present?}
  B -->|no| R401[401 webhook.missing_signature]
  B -->|yes| C[Compute HMAC-SHA256 with secret]
  C --> D{Constant-time equal?}
  D -->|no| R403[403 webhook.invalid_signature]
  D -->|yes| E{Delivery id seen?}
  E -->|yes| R200[200 duplicate]
  E -->|no| F[Store delivery + normalised event + outbox]
```

Rules:

- The raw bytes are read **before** JSON parsing; never re-serialise before computing HMAC.
- Comparison uses `subtle::ConstantTimeEq`.
- Missing signature for a route that requires one is a hard 401 — no processing.

## Supported GitHub events

| Event | Action | Stored |
| --- | --- | --- |
| `installation` / `installation_repositories` | record installation, linked repos | `integrations.metadata` |
| `pull_request` (`opened`, `synchronize`, `closed` merged) | upsert `release_changes` | yes |
| `push` | upsert commit range | yes |
| `workflow_run` (`completed`) | attach CI status to change | yes |
| others | ignored with 202 | delivery row only |

## Normalisation

GitHub payload → internal `NormalisedChange`:

| Internal field | Source |
| --- | --- |
| `provider` | `"github"` |
| `installation_id` | `payload.installation.id` |
| `repository_full_name` | `payload.repository.full_name` |
| `pr_number` | `payload.pull_request.number` |
| `commit_sha` | `payload.pull_request.head.sha` |
| `files_changed` | fetched via API (not in webhook payload) |
| `additions` / `deletions` | fetched via API |
| `changed_paths` | fetched via API (capped 500 paths) |

API enrichment happens **after** the transaction commits, in a `background_jobs` row; the webhook returns quickly.

## Replay and duplicate protection

| Layer | Mechanism |
| --- | --- |
| Delivery | unique `webhook_deliveries.delivery_id` |
| Event | unique `(provider, event_type, dedupe_key)` |
| Processing | `background_jobs` unique `(job_type, dedupe_key)` |

Duplicate → `200 { "status": "duplicate" }` so GitHub stops retrying.

## Rate limiting and abuse

- Per installation: 120 requests/min token bucket in Redis.
- Global: 1 000/min per instance.
- Exceeded → `429` with `Retry-After: 30` (GitHub retries with backoff).
- Payload size and JSON depth bounded before parsing.

## Security

- Webhook secret stored in env, rotated via Render secret update (see [integration-secret-management](../07-integrations/integration-secret-management.md)).
- GitHub private key used only for API enrichment; never logged.
- No database read occurs before signature verification (prevents timing-based probing).
- IP allowlist optional; not relied upon (GitHub publishes hook IP ranges but they change).

## Failure behaviour

| Failure | Response | Effect |
| --- | --- | --- |
| DB down | 503 | GitHub retries |
| Enrichment job fails | 202 already returned | job retried independently |
| Unknown event type | 202 | recorded, ignored |
| Malformed JSON after valid signature | 400 | recorded as `parse_failed` |

## Dependencies

[github-app-integration](../07-integrations/github-app-integration.md).

## Acceptance criteria

- Forged signature rejected with 403 and no DB write.
- Duplicate delivery idempotent and returns 200.
- Enrichment failure does not lose the change record.
- p95 webhook handling ≤ 150 ms excluding enrichment.

## Related documents

- [webhook-security](../10-security/webhook-security.md)
- [background-processing](background-processing.md)
