# Integration API

## Purpose

Specify integration listing, connection, validation and disconnection.

## Scope

`/api/v1/integrations*`. Provider-specific payloads are summarised here and detailed in [07-integrations](../07-integrations/integrations-overview.md).

## GET /api/v1/integrations

Permission `integration:manage` (admins/owners). Returns all integrations for the organisation with status, never credentials.

```json
{ "items": [
  { "id": "int_1…", "provider": "flagsmith", "status": "connected",
    "project_id": "p44…", "last_checked_at": "2026-11-29T11:58:00Z",
    "last_error": null, "metadata": { "flagsmith_project": "ReleaseMind Demo", "environment": "Production" } },
  { "id": "int_2…", "provider": "github", "status": "connected",
    "project_id": null, "last_checked_at": "2026-11-29T10:00:00Z",
    "metadata": { "installation_id": 1234567, "account": "payflow", "repository_count": 3 } }
] }
```

`status`: `connected` | `invalid_credentials` | `unreachable` | `partial` | `drift`.

## POST /api/v1/integrations/flagsmith

See [flagsmith-api](flagsmith-api.md).

## GitHub connection

| Method | Path | Purpose |
| --- | --- | --- |
| GET | `/api/v1/integrations/github/install-url` | returns the GitHub App installation URL with a signed state parameter |
| POST | `/api/v1/integrations/github/callback` | exchanges installation id, stores installation |
| GET | `/api/v1/integrations/github` | installation metadata and repositories |
| POST | `/api/v1/integrations/github/refresh` | re-reads installation repositories |

Permission `integration:manage`. The state parameter is HMAC-signed with the org id and a 10-minute expiry to prevent installation hijacking.

## DELETE /api/v1/integrations/{id}

Permission `integration:manage`. Idempotency required.

Behaviour:

1. Mark integration `deleted_at`, zero the encrypted credential (overwrite with null and record `credential_destroyed_at`).
2. Emit `integration.deleted`; the orchestrator pauses releases depending on it.
3. Return `204`.

Response header `X-Affected-Releases: 2` so the UI can state the consequence.

Errors: `404 resource.not_found`, `409 integration.in_use` when an active stage is mid-apply (retry after completion).

## POST /api/v1/integrations/{id}/validate

Permission `integration:manage`. Rate 6/min.

Performs a live provider call and updates status:

```json
{ "id": "int_1…", "status": "connected", "checked_at": "…", "latency_ms": 142 }
```

Failure returns `200` with `status: "invalid_credentials"` and `error_class` (never the raw body), so the UI can display a stable message.

## Provider call table

| Provider | Validation call | Notes |
| --- | --- | --- |
| Flagsmith | GET projects | verifies token scope |
| GitHub | GET installation | verifies app installation and permissions |

## Security notes

- Credentials are write-only: accepted on POST, never returned.
- Disconnect destroys the ciphertext.
- `install-url` state prevents attaching an installation to the wrong org.
- All provider errors are normalised to classes (auth, not_found, rate_limit, unavailable, unknown).

## Errors

| Code | HTTP |
| --- | --- |
| `integration.already_connected` | 409 |
| `integration.not_connected` | 404 |
| `integration.in_use` | 409 |
| `integration.invalid_credentials` | 502 |
| `integration.unavailable` | 503 |

## Acceptance criteria

- Listing never includes secrets (response test).
- Disconnect pauses dependent releases (integration test).
- Validation status persists and is timestamped.

## Related documents

- [integration-secret-management](../07-integrations/integration-secret-management.md)
- [screens/settings](../04-frontend/screens/settings.md)
