# API Design Standards

## Purpose

Fix conventions for routes, payloads, status codes, pagination and errors so that every endpoint is predictable.

## Scope

All ReleaseMind HTTP APIs. Route catalogues in [05-api](../05-api/api-overview.md). Provider APIs are out of scope.

## Resource naming

- Plural nouns, kebab-case: `/api/v1/releases`, `/api/v1/audit-logs`.
- Actions are verbs as sub-resources: `/releases/{id}/advance`, `/releases/{id}/verify-flags`.
- Nested only one level: `/projects/{id}/flags`, never `/organizations/{id}/projects/{id}/releases`.
- Identifiers are UUIDv7 strings, never integers, never slugs (slugs are separate fields).
- No trailing slash; `/api/v1` prefix mandatory.

## Methods

| Method | Semantics | Idempotent |
| --- | --- | --- |
| GET | read | yes |
| POST | create or command | only with `Idempotency-Key` |
| PATCH | partial update | yes (same body) |
| DELETE | soft delete | yes |
| PUT | not used | — |

## Request conventions

| Concern | Rule |
| --- | --- |
| Content type | `application/json; charset=utf-8` |
| Field naming | `snake_case` |
| Timestamps | RFC 3339 UTC with `Z` |
| Enums | lower `snake_case` strings |
| Unknown fields | rejected (`422 unknown_field`) to catch client drift |
| Booleans | explicit, no 0/1 |
| IDs in body | forbidden for tenant scope; path only |

## Response envelope

Success returns the resource directly (no `data` wrapper) for single resources; lists return:

```json
{ "items": [ ... ], "next_cursor": "eyJpZCI6..." , "has_more": true }
```

Commands return:

```json
{ "transition_id": "...", "status": "accepted", "release": { ... } }
```

Errors use the shape in [error-handling](error-handling.md).

## Status codes

| Code | Use |
| --- | --- |
| 200 | read/update success |
| 201 | created (with `Location`) |
| 202 | command accepted, async work pending |
| 204 | delete success |
| 400 | malformed request |
| 401 | missing/invalid token |
| 403 | authenticated but not permitted |
| 404 | not found or not visible (tenant hiding) |
| 409 | state conflict, duplicate, idempotency reuse |
| 413 | payload too large |
| 422 | validation failure |
| 429 | rate limited |
| 500 | unexpected |
| 503 | dependency unavailable |

## Pagination

- Cursor (keyset), not offset: `?limit=50&cursor=...`.
- Default 50, max 200 for lists, max 500 for timeline/audit.
- Cursor encodes `(sort_key, id)` base64url; opaque to clients.
- Sort default: `created_at desc, id desc`. Allowed sorts declared per route.

## Filtering and sorting

- Filters as repeated query params: `?status=running&status=paused`.
- Date ranges: `?created_after=...&created_before=...`.
- Sort: `?sort=-created_at` (leading `-` = desc), allowlisted fields only; unknown → `422`.
- Search: `?q=` on declared text fields only (trigram index required).

## Conditional requests

- `ETag` on GET detail; `If-None-Match` → `304`.
- `If-Match` required for PATCH on policies (optimistic concurrency) → `412` on mismatch.

## Headers

| Header | Direction | Purpose |
| --- | --- | --- |
| `Authorization: Bearer` | in | JWT |
| `X-Organization-Id` | in | tenant context when multi-org |
| `Idempotency-Key` | in | command dedupe |
| `X-Request-Id` | in/out | correlation (generated if absent) |
| `Retry-After` | out | 429/503 |
| `X-RateLimit-*` | out | limits |
| `Location` | out | 201 target |

## Versioning

Breaking changes require `/api/v2`. Additive fields are allowed in v1. Deprecation: `Deprecation` and `Sunset` headers for 90 days. Detail in [api-versioning](../05-api/api-versioning.md).

## Documentation requirement

Every route has: method, path, auth, permission, request schema, response schema, error codes, rate limit, idempotency behaviour, and one example request/response. Missing any of these means the route is not implementable.

## Dependencies

[error-handling](error-handling.md), [validation-strategy](validation-strategy.md).

## Acceptance criteria

- A linter (future `scripts/check-api-parity.sh`) confirms each route appears in the OpenAPI file.
- No route returns 200 for a validation failure.

## Related documents

- [api-errors](../05-api/api-errors.md)
- [pagination](../05-api/pagination.md)
- [openapi-strategy](../05-api/openapi-strategy.md)
