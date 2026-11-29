# GitHub Webhooks

## Purpose

Specify the webhook events ReleaseMind consumes, their payload fields, normalisation and processing rules.

## Scope

Receiving side. HTTP contract in [webhook-api](../05-api/webhook-api.md).

## Delivery

GitHub sends `POST /webhooks/github` with `Content-Type: application/json`, `X-GitHub-Event`, `X-GitHub-Delivery`, `X-Hub-Signature-256`. Response must be 2xx within 10 seconds or GitHub marks the delivery failed and may retry.

## Events

### `pull_request`

| Field | Use |
| --- | --- |
| `action` (`opened`, `synchronize`, `closed`, `reopened`) | create/update change; on `closed` with `merged = true` mark mergeable for release |
| `pull_request.number` | change identity |
| `pull_request.head.sha` | commit under test |
| `pull_request.base.ref` | target branch (must equal project `default_branch` for auto-linking) |
| `pull_request.title`, `.user.login`, `.additions`, `.deletions`, `.changed_files` | risk inputs |
| `repository.full_name` | project resolution |
| `installation.id` | tenant resolution |

Normalisation: upsert `release_changes` when the PR is linked to a release; otherwise store in a `pending_changes` view derived from `webhook_deliveries` for later selection in the create-release wizard (v1: `release_changes` only after linking; the wizard fetches PRs from the API instead).

### `push`

Records commit ranges for release correlation (`commit_range`), used when creating a release from commits rather than a PR.

### `installation` / `installation_repositories`

Updates integration metadata: account, repository count, repository list version. `action: deleted` marks the integration unusable.

### `workflow_run`

Records CI outcome for the commit (`ci_status`). Only `completed` events matter.

## Ignored events

Acknowledged with `202 ignored` and stored as a delivery row for debugging: `issues`, `issue_comment`, `star`, `fork`, `release`, `deployment_status`.

## Deduplication

GitHub can redeliver. Uniqueness on `(provider, delivery_id)` makes reprocessing a no-op. Additionally, PR updates produce multiple events for the same PR; `release_changes` upserts on `(release_id, provider, commit_sha)`.

## Enrichment

Webhook payloads omit changed paths. After the transaction commits, a `enrich_change` job:

1. Fetches PR files (capped 500 paths).
2. Updates `release_changes.changed_paths`, `files_changed`.
3. Emits `release.analysis.requested` if the release is in `draft`/`ready`.

Enrichment failure does not lose the change; it retries 5× and leaves paths null with `ci_status` unaffected.

## Ordering

Out-of-order delivery is possible. Rules:

- Always compare `updated_at` from the payload against stored values; never overwrite newer data with older.
- Use the PR `head.sha` as the source of truth for "current commit".

## Signature and replay

HMAC-SHA256 over the raw body with `GITHUB_WEBHOOK_SECRET`, constant-time compare. Combined with the delivery id uniqueness, a captured request cannot be replayed meaningfully. Additionally, deliveries older than 5 minutes (by GitHub's own timestamp header if present) may be rejected in hardened mode.

## Payload storage

`webhook_deliveries.payload` stores the JSON truncated to 32 KiB. PR bodies and titles can contain user text; they are tenant-scoped once resolved and purged after 30 days.

## Testing

| Test | Expectation |
| --- | --- |
| PR opened for a linked repo | change row created, enrichment queued |
| Duplicate delivery | 200, no new rows |
| Tampered signature | 403, nothing written |
| PR closed unmerged | change marked closed, no release impact |
| Repository not connected | 202 ignored, no cross-tenant write |
| Enrichment API failure | change retained, job retried |

## Dependencies

[github-app-integration](github-app-integration.md).

## Acceptance criteria

- No unverified payload is processed.
- Out-of-order events never regress stored data.
- Every event type handled is listed here.

## Related documents

- [github-app-integration](github-app-integration.md)
- [release-risk-analysis](../08-release-management/release-risk-analysis.md)
