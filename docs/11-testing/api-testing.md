# API Testing

## Purpose

Define HTTP-level tests for correctness, authorisation and idempotency.

## Scope

All public and internal routes.

## Harness

`axum::Router` built with test state (real DB, mock providers, fake clock), driven by `tower::ServiceExt::oneshot`. Auth is a test token minted by a helper that signs with a test key set.

## Test matrix per route

| Dimension | Cases |
| --- | --- |
| Auth | missing, malformed, expired, wrong issuer |
| Authorisation | each role allowed/denied |
| Tenant | own org, foreign org → 404 |
| Validation | missing field, wrong type, out-of-range, unknown field |
| Idempotency | first call, replay with same key, conflict with different body |
| State | valid state, invalid transition, already terminal |
| Errors | code, message, `request_id` present |

## Conventions

- One test per behaviour, named after the requirement.
- Assert status **and** body shape, not just status.
- Assert the error `code` string, not the human message (messages may change).
- Assert side effects: rows written, audit entries, outbox events.

## Header assertions

Every response includes `X-Request-Id`. Mutations echo `Idempotent-Replayed` on replay. Rate-limited responses include `Retry-After`.

## Example

```rust
let res = app.clone().oneshot(post("/api/v1/releases/{id}/advance")
    .header("authorization", bearer(&token))
    .header("idempotency-key", "018f…")
    .header("x-organization-id", org_id)).await?;
assert_eq!(res.status(), StatusCode::CONFLICT);
assert_eq!(error_code(res).await, "release.invalid_transition");
```

## Negative-space tests

- A route that must not exist in v1 returns 404 (e.g. `DELETE /releases/{id}`).
- A field that must be ignored is rejected (unknown field → 422), proving strictness.

## Performance guard

A small benchmark test asserts p95 handler time < 50 ms for list endpoints on 1 000 rows; catches accidental N+1 queries.

## Acceptance criteria

- Every route has the full matrix (or documented exceptions).
- Error codes asserted by string.
- No test relies on the order of JSON keys.

## Related documents

- [api-errors](../05-api/api-errors.md)
- [idempotency-headers](../05-api/idempotency-headers.md)
