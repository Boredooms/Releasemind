# API Overview

## Purpose

Provide the complete route catalogue with authentication, permission, and a link to the detailed contract for each group.

## Scope

ReleaseMind public APIs (`/api/v1`) and internal endpoints. Probe: these are ReleaseMind's own routes. Flagsmith endpoints are documented separately in [flagsmith-management-api](../07-integrations/flagsmith-management-api.md) and are **not** invented here.

## Base URLs

| Environment | Base |
| --- | --- |
| local | `http://127.0.0.1:8080` |
| staging | `https://staging-api.releasemind.app` |
| production | `https://api.releasemind.app` |

Telemetry ingest uses `https://telemetry.releasemind.app`; webhooks use `https://ingest.releasemind.app`.

## Conventions

See [api-design-standards](../03-backend/api-design-standards.md): `snake_case`, UTC RFC 3339, cursor pagination, `Idempotency-Key` on mutations, error envelope with stable codes.

## Authentication summary

| Group | Auth |
| --- | --- |
| `/me`, `/organizations*`, `/projects*`, `/releases*`, `/approvals*`, `/integrations*`, `/audit-logs`, `/decisions`, `/incidents`, `/experiments`, `/memory` | Clerk JWT + membership |
| `/telemetry/*` | API key |
| `/webhooks/*` | provider signature |
| `/health/*` | none |

## Route catalogue

### Identity and organisations → [api-authentication](api-authentication.md)

| Method | Path | Permission |
| --- | --- | --- |
| GET | `/api/v1/me` | authenticated |
| GET | `/api/v1/organizations` | authenticated |
| POST | `/api/v1/organizations` | authenticated |
| GET | `/api/v1/organizations/{id}` | `org:read` |
| PATCH | `/api/v1/organizations/{id}` | `org:update` |
| DELETE | `/api/v1/organizations/{id}` | `org:delete` |
| GET | `/api/v1/organizations/{id}/members` | `org:read` |
| POST | `/api/v1/organizations/{id}/invitations` | `member:invite` |
| GET | `/api/v1/invitations/{token}` | public (token) |
| POST | `/api/v1/invitations/{token}/accept` | authenticated |
| PATCH | `/api/v1/organizations/{id}/members/{member_id}` | `member:update_role` |
| DELETE | `/api/v1/organizations/{id}/members/{member_id}` | `member:remove` |

### Projects and keys

| Method | Path | Permission |
| --- | --- | --- |
| GET/POST | `/api/v1/projects` | `project:read` / `project:create` |
| GET/PATCH/DELETE | `/api/v1/projects/{id}` | `project:read` / `project:update` / `project:delete` |
| GET | `/api/v1/projects/{id}/flags` | `project:read` |
| GET | `/api/v1/projects/{id}/segments` | `project:read` |
| GET/POST | `/api/v1/projects/{id}/api-keys` | `apikey:manage` |
| DELETE | `/api/v1/projects/{id}/api-keys/{key_id}` | `apikey:manage` |
| GET | `/api/v1/projects/{id}/dashboard` | `project:read` |
| GET | `/api/v1/projects/{id}/policy` | `project:read` |
| PATCH | `/api/v1/projects/{id}/policy` | `policy:manage` |

### Releases → [release-api](release-api.md)

| Method | Path | Permission |
| --- | --- | --- |
| GET/POST | `/api/v1/releases` | `release:read` / `release:create` |
| GET | `/api/v1/releases/{id}` | `release:read` |
| POST | `/api/v1/releases/{id}/analyze` | `release:create` |
| POST | `/api/v1/releases/{id}/start` | `release:start` |
| POST | `/api/v1/releases/{id}/advance` | `release:advance` |
| POST | `/api/v1/releases/{id}/pause` | `release:pause` |
| POST | `/api/v1/releases/{id}/resume` | `release:resume` |
| POST | `/api/v1/releases/{id}/rollback` | `release:rollback` |
| POST | `/api/v1/releases/{id}/approve` | `approval:decide` |
| POST | `/api/v1/releases/{id}/reject` | `approval:decide` |
| POST | `/api/v1/releases/{id}/verify-flags` | `release:advance` |
| GET | `/api/v1/releases/{id}/timeline` | `release:read` |
| POST | `/api/v1/releases/preview-risk` | `release:create` |

### Telemetry → [telemetry-api](telemetry-api.md)

| Method | Path | Auth |
| --- | --- | --- |
| POST | `/api/v1/telemetry/events` | API key |
| POST | `/api/v1/telemetry/batches` | API key |
| GET | `/api/v1/releases/{id}/telemetry` | JWT `release:read` |
| GET | `/api/v1/releases/{id}/health` | JWT `release:read` |

### Approvals and decisions → [approval-api](approval-api.md)

| Method | Path | Permission |
| --- | --- | --- |
| GET | `/api/v1/approvals` | `release:read` |
| GET | `/api/v1/approvals/{id}` | `release:read` |
| POST | `/api/v1/approvals/{id}/approve` | `approval:decide` |
| POST | `/api/v1/approvals/{id}/reject` | `approval:decide` |
| GET | `/api/v1/decisions` | `release:read` |

### Flagsmith read-through → [flagsmith-api](flagsmith-api.md)

| Method | Path | Permission |
| --- | --- | --- |
| GET | `/api/v1/integrations/flagsmith` | `integration:manage` |
| POST | `/api/v1/integrations/flagsmith` | `integration:manage` |
| GET | `/api/v1/projects/{id}/flags` | `project:read` |
| GET | `/api/v1/projects/{id}/segments` | `project:read` |
| POST | `/api/v1/releases/{id}/verify-flags` | `release:advance` |

### Integrations, audit, health

| Method | Path | Permission |
| --- | --- | --- |
| GET | `/api/v1/integrations` | `integration:manage` |
| DELETE | `/api/v1/integrations/{id}` | `integration:manage` |
| GET | `/api/v1/audit-logs` | `audit:read` |
| GET | `/api/v1/audit-logs/export` | `audit:read` |
| GET | `/health/live` | none |
| GET | `/health/ready` | none |
| GET | `/api/v1/system-status` | authenticated |

### Incidents, experiments, memory

| Method | Path | Permission |
| --- | --- | --- |
| GET | `/api/v1/incidents` | `release:read` |
| GET | `/api/v1/incidents/{id}` | `release:read` |
| POST | `/api/v1/incidents` | `release:pause` |
| PATCH | `/api/v1/incidents/{id}` | `release:pause` |
| GET | `/api/v1/releases/{id}/autopsy` | `audit:read` |
| POST | `/api/v1/releases/{id}/autopsy/notes` | `release:pause` |
| GET | `/api/v1/experiments` | `release:read` |
| GET | `/api/v1/experiments/{id}` | `release:read` |
| GET | `/api/v1/memory/similar` | `release:read` |

## Response examples

Single resource:

```json
{ "id": "018f3b3e-6a1c-7c9e-9c0a-2a1b3c4d5e6f", "name": "Payment Engine V2", "status": "running" }
```

List:

```json
{ "items": [ { "id": "…" } ], "next_cursor": "eyJjcmVhdGVkX2F0IjoiMjAyNi0xMS0yOVQxMjowMDowMFoiLCJpZCI6Ii4uLiJ9", "has_more": true }
```

Command:

```json
{ "transition_id": "…", "status": "accepted", "release": { "id": "…", "status": "awaiting_approval" } }
```

## Contract sources

- Machine-readable: `openapi/releasemind-v1.yaml` (see [openapi-strategy](openapi-strategy.md)).
- Client types regenerated from it; parity enforced in CI.

## Dependencies

[api-design-standards](../03-backend/api-design-standards.md).

## Acceptance criteria

- Every route in this catalogue has a detailed spec somewhere in `docs/05-api`.
- No route in this catalogue performs a provider write synchronously.
- Route count in the OpenAPI file equals the count here (parity script).

## Related documents

- [service-boundaries](../02-architecture/service-boundaries.md)
- [api-errors](api-errors.md)
