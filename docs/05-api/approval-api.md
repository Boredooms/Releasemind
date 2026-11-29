# Approval API

## Purpose

Specify approval creation, listing, decision and the decision-read endpoints.

## Scope

`/api/v1/approvals*`, `/api/v1/decisions`. Workflow semantics in [approval-workflow](../08-release-management/approval-workflow.md).

## Object

```json
{
  "id": "a1…",
  "organization_id": "b20…",
  "release_id": "9a1c…",
  "stage_id": "s2…",
  "kind": "stage_advance",
  "from_percentage": 1,
  "to_percentage": 10,
  "status": "pending",
  "requested_by": "user_…",
  "requested_at": "2026-11-29T12:01:00Z",
  "expires_at": "2026-11-30T12:01:00Z",
  "decided_by": null,
  "decided_at": null,
  "consumed_at": null,
  "reason": null,
  "decision_id": "d9…"
}
```

`kind`: `stage_advance` | `rollback` | `kill_switch`. `status`: `pending` | `approved` | `rejected` | `expired` | `cancelled`.

## GET /api/v1/approvals

Permission `release:read`. Filters: `status`, `project_id`, `release_id`, `expiring_before`. Sort default `expires_at asc`.

Returns items plus `summary: { pending: 3, expiring_soon: 1 }` when `include=summary`.

## GET /api/v1/approvals/{id}

Returns approval + `evidence` (latest decision with checks) + `policy` (approver requirement, ttl, self-approval allowed) + `release_summary`.

## POST /api/v1/approvals/{id}/approve

Permission `approval:decide`. Idempotency required.

Request `{ "reason": "Payment success stable at 99.2% for 30m" }` (≥ 10 chars).

Preconditions enforced server-side, in order:

1. Approval `status = pending`.
2. Not expired (`now < expires_at`).
3. Actor has `approval:decide` in the org.
4. Actor ≠ `requested_by` unless `allow_self_approval`.
5. `to_percentage` equals the stage's current percentage.
6. Release is still in `awaiting_approval` for that stage.
7. Latest decision for the stage is `PASS` and not older than 2 window lengths.

Responses:

| Case | Status | Code |
| --- | --- | --- |
| Approved | 200 | — (body: approval + `release.next_action`) |
| Expired | 409 | `approval.expired` |
| Already decided | 409 | `approval.already_decided` |
| Self-approval | 403 | `approval.self_approval_forbidden` |
| Stage changed | 409 | `approval.stage_mismatch` |
| Evidence stale | 409 | `release.evidence_insufficient` |

Side effects: approval `approved`, audit, outbox `approval.decided` → orchestrator applies and verifies.

Note: approval does not itself change exposure; it authorises the orchestrator.

## POST /api/v1/approvals/{id}/reject

Same preconditions minus 6/7. Request `{ "reason": "Failure rate trending up" }` (required).

Response `200`. Effect: approval `rejected`; release returns to `running` at the current stage (remains `awaiting_approval` until decided; on rejection it returns to `running`), audit, outbox.

## GET /api/v1/decisions

Permission `release:read`. Filters: `release_id`, `result`, `stage_id`, dates.

```json
{ "items": [
  { "id": "d9…", "release_id": "…", "stage_id": "s2…", "result": "pass",
    "checks": [
      { "name": "payment_failure_rate", "observed": 0.8, "threshold": 1.5, "comparator": "lte", "passed": true },
      { "name": "p95_latency_ms", "observed": 280, "threshold": 500, "comparator": "lte", "passed": true },
      { "name": "error_rate", "observed": 0.8, "threshold": 2.0, "comparator": "lte", "passed": true },
      { "name": "minimum_sample_count", "observed": 1000, "threshold": 100, "comparator": "gte", "passed": true }
    ],
    "window_start": "2026-11-29T11:55:00Z", "window_end": "2026-11-29T12:00:00Z",
    "sample_count": 1000, "inputs_hash": "sha256:…", "evaluator_version": "1.0.0",
    "evaluated_at": "2026-11-29T12:00:05Z" }
], "next_cursor": null, "has_more": false }
```

`result`: `pass` | `block` | `unknown`. For `unknown`, `checks` includes `{ "name": "sample_sufficiency", "observed": 12, "threshold": 100, "passed": false }`.

## Notifications

Approval creation enqueues an email (see [maintenance-worker-service](../03-backend/maintenance-worker-service.md)). The API response includes `notifications: [{ "channel": "email", "status": "queued" }]` so the UI can state delivery expectations.

## Dependencies

[release-api](release-api.md).

## Acceptance criteria

- Concurrent approvals: exactly one succeeds; the other receives `409`.
- Expired approval cannot approve (clock checked server-side).
- Decision records are immutable.
- Rejection returns the release to its previous running state with audit.

## Related documents

- [approval-workflow](../08-release-management/approval-workflow.md)
- [rollback-policy](../08-release-management/rollback-policy.md)
