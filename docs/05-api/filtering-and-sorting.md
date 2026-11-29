# Filtering and Sorting

## Purpose

Define allowed filters, repeated parameters and sort semantics per collection.

## Scope

All list endpoints.

## Filter syntax

| Pattern | Example | Semantics |
| --- | --- | --- |
| Repeated value (OR) | `?status=running&status=paused` | status IN (…) |
| Comma list | `?status=running,paused` | equivalent |
| Range | `?created_after=2026-11-01T00:00:00Z&created_before=…` | half-open `[after, before)` |
| Exact id | `?project_id=<uuid>` | equality, scoped |
| Text search | `?q=payment` | declared fields only |
| Boolean | `?has_incident=true` | explicit only |

Unknown parameter → `422 validation.unknown_filter`. This is deliberate: silently ignoring a filter produces wrong dashboards.

## Per-endpoint filters

| Endpoint | Filters | Sort |
| --- | --- | --- |
| `/releases` | `status`, `project_id`, `risk_level`, `owner_id`, `feature_key`, `created_after/before`, `q` (name) | `created_at`, `updated_at`, `risk` |
| `/approvals` | `status`, `project_id`, `release_id`, `expiring_before` | `expires_at`, `created_at` |
| `/decisions` | `release_id`, `result`, `stage_id`, `evaluated_after/before` | `evaluated_at` |
| `/audit-logs` | `actor_id`, `action`, `subject_type`, `subject_id`, `release_id`, `occurred_after/before` | `occurred_at` |
| `/incidents` | `status`, `severity`, `project_id`, `release_id` | `started_at` |
| `/projects` | `q` (name), `has_active_release`, `connection_status` | `created_at`, `name` |
| `/flags` | `q` (key), `enabled` | `key` |
| `/experiments` | `status`, `project_id`, `feature_key` | `created_at` |

## Sort syntax

`?sort=-created_at` (leading `-` descending). Multiple: `?sort=risk,-created_at`. Allowlisted only; unknown field → `422 validation.unknown_filter`.

Default: `-created_at`. Ties broken by `id` for stable keyset pagination.

## Search (`q`)

- Applied to a single declared column per endpoint (e.g. `releases.name`).
- Case-insensitive, trigram index; minimum 2 characters; max 100.
- Never searches JSON payloads in v1 (cost and privacy).
- Results ranked by similarity then recency.

## Combining

All filters are ANDed; repeated values within one filter are ORed. Documented example:

```text
GET /api/v1/releases?status=paused,awaiting_approval&project_id=<id>&created_after=2026-11-01T00:00:00Z&sort=-updated_at&limit=25
```

## Validation and errors

| Case | Response |
| --- | --- |
| Unknown filter | `422 validation.unknown_filter` |
| Bad date format | `422 validation.failed` |
| `created_after` > `created_before` | `422 validation.failed` |
| Filter value not in enum | `422 validation.failed` |

## Performance

Every allowed filter must have an index path (see [indexes-and-performance](../06-database/indexes-and-performance.md)). A new filter requires an index or a justification with a measured query plan.

## Dependencies

[pagination](pagination.md).

## Acceptance criteria

- Filter allowlists defined in code per route, serialised into the OpenAPI spec.
- Unknown filters rejected (test).
- Each filter has an index or documented exception.

## Related documents

- [api-design-standards](../03-backend/api-design-standards.md)
