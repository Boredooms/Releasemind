# Release API

## Purpose

Specify every release endpoint: request, response, validation, errors, idempotency and side effects.

## Scope

`/api/v1/releases*`. State semantics in [release-state-machine](../08-release-management/release-state-machine.md).

## Common objects

```json
{
  "id": "9a1c…",
  "organization_id": "b20…",
  "project_id": "p44…",
  "name": "Payment Engine V2",
  "environment": "production",
  "status": "running",
  "risk_level": "high",
  "flagsmith_feature": "release_payment_v2",
  "flagsmith_segment": "payment_v2_canary",
  "current_stage_id": "s2…",
  "current_percentage": 10,
  "target_percentage": 25,
  "policy_snapshot_hash": "sha256:….", 
  "created_by": "user_…",
  "created_at": "2026-11-28T09:00:00Z",
  "started_at": "2026-11-28T10:00:00Z",
  "completed_at": null,
  "version": 7
}
```

`version` increments on every state change and is used for optimistic conflict reporting.

## POST /api/v1/releases

Auth: JWT. Permission: `release:create`. Idempotency: required.

Request:

```json
{
  "project_id": "p44…",
  "name": "Payment Engine V2",
  "environment": "production",
  "changes": [ { "provider": "github", "pr_number": 142, "commit_sha": "a1b2c3d" } ],
  "flags": [ { "feature_key": "release_payment_v2", "segment_key": "payment_v2_canary" } ],
  "stages": [ { "percentage": 1 }, { "percentage": 5 }, { "percentage": 10 }, { "percentage": 25 }, { "percentage": 50 }, { "percentage": 100 } ],
  "window_seconds": 300,
  "policy": { "max_payment_failure_rate": 1.5, "max_error_rate": 2.0, "max_p95_latency_ms": 500, "minimum_sample_count": 100, "approval_required_for_every_stage": true, "approval_ttl_seconds": 86400, "rollback_requires_approval": true }
}
```

Validation: stages ascending, terminal 100, ≤ 8; environment mapped; feature exists in mapping; policy in range ([validation-strategy](../03-backend/validation-strategy.md)).

Response `201` with `Location: /api/v1/releases/{id}` and the release object. Errors: `422 release.invalid_stages`, `422 release.feature_required`, `422 release.environment_unmapped`, `409 resource.conflict`, `403 authz.forbidden`.

Side effects: insert release, stages, flags, policy snapshot; audit `release.created`; outbox `release.created`.

## GET /api/v1/releases

Filters: [filtering-and-sorting](filtering-and-sorting.md). Pagination: cursor.

Response `{ "items": [release…], "next_cursor": …, "has_more": bool }`. Each item includes `latest_decision` summary (result, evaluated_at) and `health` when available.

## GET /api/v1/releases/{id}

Response: release + `stages[]` + `latest_decision` + `latest_verification` + `pending_approval` (nullable) + `next_action` (server-computed string enum: `start|request_approval|advance|wait|resume|rollback|none`).

`next_action` is computed by the domain; the UI does not infer it.

## POST /api/v1/releases/{id}/analyze

Permission `release:create`. Requires status `draft`. Response `202` `{ "transition_id": "…", "status": "accepted" }`.

Effect: status → `analyzing`, outbox `release.analysis.requested`. Errors: `409 release.invalid_transition`.

## POST /api/v1/releases/{id}/start

Permission `release:start`. Requires `ready`. Body optional `{ "reason": "…" }`.

Response `202`:

```json
{ "transition_id": "…", "status": "accepted", "release": { "status": "running", "current_percentage": 1 } }
```

Note: the release status becomes `running` synchronously; provider application happens asynchronously. Errors: `409 release.invalid_transition`, `409 integration.drift_detected`.

## POST /api/v1/releases/{id}/advance

Permission `release:advance`. Preconditions: current stage `active`, latest decision `PASS`, approval valid if required.

Request `{ "reason": "Metrics healthy over 30m", "approval_id": "a1…" }` (`approval_id` required when policy requires approval).

Responses:

| Case | Status | Body |
| --- | --- | --- |
| Accepted | 202 | `{ transition_id, status: "accepted", release }` |
| Approval required | 409 | `approval.required` with `details: [{ field: "approval_id", issue: "required" }]` |
| Evidence insufficient | 409 | `release.evidence_insufficient` |
| Not the current stage | 409 | `release.invalid_transition` |

## POST /api/v1/releases/{id}/pause

Permission `release:pause`. Body `{ "reason": "…" }` (≥ 10 chars). Response `200` with updated release. No provider write.

## POST /api/v1/releases/{id}/resume

Permission `release:resume`. Requires `paused` and no active rollback. Response `200`.

## POST /api/v1/releases/{id}/rollback

Permission `release:rollback`. Body `{ "mode": "previous_percentage" | "disable_feature", "reason": "…", "approval_id"?: "…" }`.

If policy requires approval and none is supplied → `202` creating a rollback approval; response includes `approval_id`. Otherwise `202` executing. Errors: `409 release.invalid_transition`, `422 validation.failed` (bad mode).

## POST /api/v1/releases/{id}/approve  ·  /reject

Legacy convenience routes operating on the pending approval of the release. Permission `approval:decide`. Body `{ "reason": "…" }`.

They resolve the single pending approval; if none or multiple → `409 approval.not_pending`. Prefer [approval-api](approval-api.md) routes.

## POST /api/v1/releases/{id}/verify-flags

Permission `release:advance`. Triggers read-back and identity probes without changing exposure.

Response `202`. On completion the verification appears on the release. Errors: `409 integration.resource_missing`, `503 integration.unavailable`.

## GET /api/v1/releases/{id}/timeline

Query: `cursor`, `limit` (≤ 500), `types` (repeated).

```json
{ "items": [
    { "id": "e1…", "occurred_at": "2026-11-29T12:00:00Z", "type": "flagsmith.state.verified",
      "actor": { "type": "system", "id": null }, "summary": "10% verified for payment_v2_canary",
      "release_id": "…", "metadata": { "stage_id": "…", "operation_id": "…" } }
  ], "next_cursor": null, "has_more": false }
```

## POST /api/v1/releases/preview-risk

Permission `release:create`. Body `{ "project_id", "commit_sha"?, "pr_number"? }`. Returns `{ "risk_level": "...", "score": 65, "signals": [ { "signal": "billing_path", "weight": 30, "detail": "src/payments/*" } ], "rules_version": 1 }`. Performs no writes.

## Dependencies

[release-state-machine](../08-release-management/release-state-machine.md), [idempotency-headers](idempotency-headers.md).

## Acceptance criteria

- Every command returns `202` when work is asynchronous, never a false `200` with pending state.
- `next_action` matches the state machine for all states.
- Provider writes never occur inside these handlers.

## Related documents

- [approval-api](approval-api.md)
- [flagsmith-api](flagsmith-api.md)
