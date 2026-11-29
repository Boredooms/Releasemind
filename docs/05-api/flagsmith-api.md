# Flagsmith API (ReleaseMind surface)

## Purpose

Define ReleaseMind's endpoints that expose Flagsmith data, and the mapping to the provider calls they make.

## Scope

ReleaseMind routes only. The provider's own endpoints are catalogued in [flagsmith-management-api](../07-integrations/flagsmith-management-api.md).

## Principle

The browser never calls Flagsmith. Every provider interaction goes through a ReleaseMind service, which holds the token, applies tenant scoping and normalises the response.

## Routes

### GET /api/v1/integrations/flagsmith

Permission `integration:manage`. Returns masked metadata only:

```json
{ "id": "int_…", "provider": "flagsmith",
  "status": "connected",
  "project_name": "ReleaseMind Demo",
  "project_id": 1234,
  "environment": { "name": "Production", "key_suffix": "…c9" },
  "token_last4": "9f2c",
  "last_checked_at": "2026-11-29T11:58:00Z",
  "features_count": 12, "segments_count": 4 }
```

Never returns the token, the full environment key, or provider error bodies.

### POST /api/v1/integrations/flagsmith

Permission `integration:manage`. Idempotency required.

Request `{ "project_id": "p44…", "organization_token": "<secret>", "environment_name": "Production" }`.

Behaviour:

1. Validate the token by calling the provider's projects endpoint.
2. Resolve project and environment; store `flagsmith_project_id`, `flagsmith_environment_key` (encrypted, with key version), display metadata.
3. Return `201` with the masked representation.

Errors: `502 integration.invalid_credentials`, `503 integration.unavailable`, `504 integration.timeout`, `409 integration.already_connected`.

### GET /api/v1/projects/{id}/flags

Permission `project:read`. Query: `q`, `enabled`, `refresh=true` (rate-limited 1/min).

```json
{ "items": [
  { "key": "release_payment_v2", "name": "Payment Engine V2", "type": "FLAG",
    "enabled": false, "segment_overrides": 1, "identity_overrides": 0,
    "last_read_at": "2026-11-29T11:58:00Z", "drift": false }
], "read_at": "2026-11-29T11:58:00Z", "stale": false }
```

`enabled` is the **environment default**. Segment overrides are summarised, not expanded (see the feature detail route in [screens/flagsmith](../04-frontend/screens/flagsmith.md)).

### GET /api/v1/projects/{id}/segments

Permission `project:read`.

```json
{ "items": [
  { "id": 812, "name": "payment_v2_canary", "description": "Payment V2 canary",
    "rules": [ { "type": "ALL", "conditions": [], "percentage_split": 10 } ],
    "feature_overrides": [ { "feature": "release_payment_v2", "enabled": true } ],
    "last_read_at": "2026-11-29T11:58:00Z" }
], "read_at": "…", "stale": false }
```

Rules are normalised into a stable shape; unknown provider rule types are returned as `{ "type": "unsupported", "raw_type": "…" }` and flagged `partial: true` so the UI can warn without failing.

### POST /api/v1/releases/{id}/verify-flags

Permission `release:advance`. Idempotency required.

Request `{ "probe_count": 10 }` (optional; server default).

Response `202 { "verification_id": "…", "status": "accepted" }`. On completion:

```json
{ "verification_id": "…", "release_id": "…", "stage_id": "…",
  "desired": { "segment_id": 812, "percentage": 10, "feature_enabled_for_segment": true },
  "observed": { "segment_id": 812, "percentage": 10, "feature_enabled_for_segment": true },
  "result": "match", "probes_passed": 10, "probes_total": 10,
  "environment_default_unchanged": true,
  "verified_at": "2026-11-29T12:04:31Z" }
```

Mismatch returns `result: "mismatch"` with a `diff` array; the release pauses.

## Provider call map

| ReleaseMind route | Provider operation |
| --- | --- |
| connect | list projects; resolve environment |
| flags | read feature states for environment |
| segments | list segments for project |
| verify | read segment; evaluate identities |

Exact provider paths, query parameters and version differences: [flagsmith-management-api](../07-integrations/flagsmith-management-api.md). ReleaseMind routes are stable regardless of provider path changes; adapters absorb them.

## Caching

Redis, 300 s TTL per `(integration_id, resource)`. `refresh=true` bypasses and rewrites. Responses include `read_at` and `stale` so the UI never presents cached data as live.

## Errors

| Case | HTTP | Code |
| --- | --- | --- |
| Not connected | 404 | `integration.not_connected` |
| Token rejected | 502 | `integration.invalid_credentials` |
| Timeout | 504 | `integration.timeout` |
| Feature/segment missing | 502 | `integration.resource_missing` |
| Drift at command time | 409 | `integration.drift_detected` |

## Security

Token encrypted at rest (AES-256-GCM, AAD = integration id, versioned key). Never logged. Never returned. Provider error bodies truncated and redacted before storage.

## Acceptance criteria

- No route returns the token or full environment key.
- Cached responses always carry `read_at` and `stale`.
- Unsupported provider constructs degrade with `partial: true`, never crash the endpoint.

## Related documents

- [flagsmith-integration](../07-integrations/flagsmith-integration.md)
- [flagsmith-verification](../07-integrations/flagsmith-verification.md)
