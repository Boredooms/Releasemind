# Audit API

## Purpose

Specify reading and exporting the append-only audit record.

## Scope

`/api/v1/audit-logs*`. Schema in [audit-schema](../06-database/audit-schema.md).

## GET /api/v1/audit-logs

Permission `audit:read`. Filters: `actor_id`, `action`, `subject_type`, `subject_id`, `release_id`, `occurred_after`, `occurred_before`. Sort `occurred_at` desc. Limit ≤ 500.

```json
{ "items": [
  { "id": "ev_…",
    "occurred_at": "2026-11-29T12:04:31Z",
    "actor": { "type": "system", "id": null, "label": "orchestrator" },
    "action": "flagsmith.state.verified",
    "subject": { "type": "release", "id": "9a1c…", "label": "Payment Engine V2" },
    "result": "success",
    "before": { "stage_status": "applying", "percentage": 10 },
    "after": { "stage_status": "active", "percentage": 10 },
    "correlation_id": "c1…",
    "request_id": null,
    "organization_id": "b20…" }
], "next_cursor": "…", "has_more": true }
```

Rules:

- `before`/`after` contain only fields whose values changed.
- Sensitive values (tokens, keys) are redacted as `"[redacted]"` at write time, not at read time.
- Ordering is `occurred_at asc, id asc` for forward traversal and `desc` by default; both directions supported through cursor.

## GET /api/v1/audit-logs/export

Permission `audit:read` plus org setting `audit_export_enabled`. Rate 5/min.

Query: same filters, optional `format=csv|json` (default csv), `release_id` strongly recommended.

Response: `202` with `{ "export_id": "…", "status": "queued" }`, or `200` with a signed URL when small (< 5 000 rows):

```json
{ "url": "https://…/exports/…?signature=…", "expires_at": "2026-11-29T12:10:00Z", "row_count": 3421 }
```

Exports are organisation-scoped, never cross-tenant, and expire after 5 minutes. Large exports are produced by the maintenance worker and delivered by email link.

## Action vocabulary

Stable strings, dot-namespaced: `auth.session.created`, `organization.created`, `organization.member.invited`, `organization.member.role_changed`, `project.created`, `integration.connected`, `integration.disconnected`, `release.created`, `release.started`, `release.advanced`, `release.paused`, `release.resumed`, `release.rolled_back`, `release.kill_switch`, `approval.requested`, `approval.approved`, `approval.rejected`, `approval.expired`, `flagsmith.override.updated`, `flagsmith.state.verified`, `verification.failed`, `telemetry.window.completed`, `guardrail.evaluated`, `drift.detected`, `drift.resolved`, `incident.opened`, `incident.resolved`, `apikey.created`, `apikey.revoked`.

## Immutability

No endpoint mutates or deletes audit rows. Database privileges revoke `UPDATE`/`DELETE` for the application role. Correction is expressed as a new event (`audit.corrected` referencing the original id), never an edit.

## Retention

24 months, then pruned in batches by the maintenance worker. Export before pruning is an operator responsibility documented in [audit-security](../10-security/audit-security.md).

## Errors

| Code | HTTP |
| --- | --- |
| `authz.forbidden` | 403 (no `audit:read`) |
| `audit.export_disabled` | 403 |
| `validation.invalid_cursor` | 422 |
| `payload.too_large` | 413 (export range too wide → use async) |

## Acceptance criteria

- No write path exists in the API.
- Redaction happens at write time (verified by test inserting a fake token field).
- Export never includes another organisation's rows.

## Related documents

- [audit-security](../10-security/audit-security.md)
- [screens/settings](../04-frontend/screens/settings.md)
