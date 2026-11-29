# Idempotency Headers

## Purpose

Define the client-facing contract for `Idempotency-Key` and its observable behaviour.

## Scope

HTTP layer. Internal mechanism in [idempotency](../03-backend/idempotency.md).

## Header

```http
Idempotency-Key: 018f3b3e-6a1c-7c9e-9c0a-2a1b3c4d5e6f
```

Format: UUIDv7 recommended; any string 16–128 chars of `[A-Za-z0-9_-]` accepted. Keys are scoped to `(organization_id, endpoint, key)`.

## Required on

`POST /releases`, `/releases/{id}/start|advance|pause|resume|rollback|analyze|verify-flags`, `/releases/{id}/approve|reject`, `/approvals/{id}/approve|reject`, `POST /organizations`, `POST /projects`, `POST /integrations/flagsmith`, `POST /projects/{id}/api-keys`.

Missing on those routes → `422 validation.failed` with `details: [{ field: "Idempotency-Key", issue: "required" }]`.

## Behaviour

| Scenario | Response |
| --- | --- |
| First use | normal response, key stored with body hash and response |
| Replay, same body, completed | stored status + body, header `Idempotent-Replayed: true` |
| Replay, same body, in progress | `409 idempotency.in_progress`, `Retry-After: 2` |
| Replay, different body | `409 idempotency.key_reuse` |
| After 24 h | key pruned; treated as new |

## Retention

24 hours from completion (`idempotency_keys.created_at`). Response bodies capped at 64 KiB; larger responses are replayed as status only with `Idempotent-Replayed: true` and no body.

## Interaction with async commands

Commands return `202` with a `transition_id`. Replaying the same key returns the same `transition_id` — clients can safely poll `GET /releases/{id}` afterwards.

## Client guidance

- Generate a key per user intent (button press), not per retry.
- Reuse the key for network-level retries.
- Generate a new key for a genuinely new intent (e.g. advancing again after a pause).

## Testing

- Same key twice → one row, identical response.
- Same key, mutated body → 409.
- Concurrent same key → one 202, one 409.

## Dependencies

[api-design-standards](../03-backend/api-design-standards.md).

## Acceptance criteria

- All listed routes reject a missing key.
- Replay never re-executes a provider write.

## Related documents

- [release-api](release-api.md)
- [idempotency](../03-backend/idempotency.md)
