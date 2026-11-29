# Pagination

## Purpose

Define cursor pagination so that large collections are stable, cheap and resumable.

## Scope

All list endpoints.

## Contract

Request: `?limit=50&cursor=<opaque>`

| Param | Rule |
| --- | --- |
| `limit` | 1–200 (500 for `timeline`, `audit-logs`); default 50 |
| `cursor` | opaque base64url; absent for first page |
| `direction` | `forward` (default) or `backward` |

Response:

```json
{ "items": [ … ], "next_cursor": "eyJ0IjoxNzY0…", "prev_cursor": null, "has_more": true }
```

## Cursor contents

`{ "sort_value": <timestamp or number>, "id": "<uuid>" }` encoded base64url. Server decodes and validates; invalid → `422 validation.invalid_cursor`.

Keyset query pattern:

```sql
SELECT * FROM releases
WHERE organization_id = $1
  AND (created_at, id) < ($cursor_ts, $cursor_id)
ORDER BY created_at DESC, id DESC
LIMIT $2 + 1;
```

`+1` row determines `has_more` without a count.

## Sorting interaction

Allowed sort fields per endpoint: `created_at`, `updated_at`, `occurred_at` (audit/timeline), `name` (projects). The cursor encodes the active sort; changing `sort` invalidates the cursor (`422`, or client resets).

## Stability guarantees

- Keyset pagination is stable under concurrent inserts (newer items appear at the head; no duplicates within a traversal).
- No total count is provided by default; `?include=total` is allowed only on `audit-logs` and `releases` (uses `COUNT(*)` on a filtered index) and is rate-limited.

## Client acceptance rules

- Never construct cursors client-side.
- Stop when `has_more` is false.
- On `422 validation.invalid_cursor`, restart from page 1 with the current filters.

## Anti-patterns

| Banned | Reason |
| --- | --- |
| Offset pagination | skips/duplicates under writes |
| `page`/`per_page` params | not part of the contract |
| Client-side total for UI math | expensive and stale |

## Testing

- Insert rows between pages and assert no duplicates or omissions.
- Cursor tampering returns 422, never 500.
- Limit bounds enforced.

## Dependencies

[api-design-standards](../03-backend/api-design-standards.md).

## Acceptance criteria

- Every list endpoint implements the same shape.
- Pagination tests cover concurrent insert and delete.

## Related documents

- [filtering-and-sorting](filtering-and-sorting.md)
