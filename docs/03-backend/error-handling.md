# Error Handling

## Purpose

Define the error taxonomy, the wire format, the mapping from Rust errors to HTTP, and the rule that errors never leak internals.

## Scope

All services. Client-facing codes in [api-errors](../05-api/api-errors.md).

## Wire format

```json
{
  "error": {
    "code": "release.invalid_transition",
    "message": "Release cannot advance from 'paused'.",
    "details": [{ "field": "status", "issue": "expected 'running'" }],
    "request_id": "01J...",
    "retryable": false
  }
}
```

Rules: `code` is stable and namespaced (`area.reason`); `message` is human-readable and safe; `details` is optional and machine-usable; never include SQL, stack traces, provider bodies or secrets.

## Taxonomy

| Layer | Type | Example | Maps to |
| --- | --- | --- | --- |
| Domain | `TransitionError`, `PolicyError` | `IllegalTransition` | 409 |
| Application | `UseCaseError` | `ApprovalExpired` | 409 |
| Persistence | `RepoError` | `UniqueViolation`, `NotFound` | 409 / 404 |
| Integration | `ProviderError` | `Timeout`, `Unauthorized`, `RateLimited` | 502/503/429 |
| Auth | `AuthError` | `Expired`, `InvalidSignature`, `NotMember` | 401/404 |

## Mapping table

| Rust error | HTTP | Code | Retryable |
| --- | --- | --- | --- |
| `AuthError::Missing` | 401 | `auth.missing_token` | no |
| `AuthError::Invalid` | 401 | `auth.invalid_token` | no |
| `AuthError::Expired` | 401 | `auth.token_expired` | no |
| `AuthError::JwksUnavailable` | 503 | `auth.jwks_unavailable` | yes |
| `AuthzError::Forbidden` | 403 | `authz.forbidden` | no |
| `RepoError::NotFound` | 404 | `resource.not_found` | no |
| `RepoError::UniqueViolation` | 409 | `resource.conflict` | no |
| `RepoError::Unavailable` | 503 | `db.unavailable` | yes |
| `TransitionError::Illegal` | 409 | `release.invalid_transition` | no |
| `TransitionError::EvidenceInsufficient` | 409 | `release.evidence_insufficient` | no |
| `ApprovalError::Expired` | 409 | `approval.expired` | no |
| `ApprovalError::Consumed` | 409 | `approval.already_consumed` | no |
| `ApprovalError::SelfApproval` | 403 | `approval.self_approval_forbidden` | no |
| `ProviderError::Unauthorized` | 502 | `integration.invalid_credentials` | no |
| `ProviderError::RateLimited` | 429 | `integration.rate_limited` | yes |
| `ProviderError::Timeout` | 504 | `integration.timeout` | maybe (reconcile) |
| `ProviderError::Unavailable` | 503 | `integration.unavailable` | yes |
| `VerificationError::Mismatch` | 409 | `verification.mismatch` | no |
| `ValidationError` | 422 | `validation.failed` | no |
| `TenantError::Mismatch` | 404 | `resource.not_found` | no |

## Conversion implementation

Each service implements `IntoResponse` for its top-level error type, delegating to a shared `api::error::ApiError` in `crates/api`. Mapping lives in one place; handlers use `?` only.

## Logging policy

| Severity | Emitted when | Includes |
| --- | --- | --- |
| `error` | 5xx, provider failure after retries, dead letter | code, request_id, release_id, safe context |
| `warn` | 429, degraded mode, verification retry | same |
| `info` | state transitions, approvals | ids only |
| `debug` | validation failures | field names, not values |

Never log: tokens, provider credentials, raw request bodies, end-user identifiers, full telemetry payloads.

## Provider error translation

Provider bodies are parsed into typed errors; the original message is stored in `release_operations.error` (truncated 500 chars, redacted) but never returned to the client. Client sees `integration.timeout` etc.

## Invariant

If an operation failed, the response status MUST be ≥ 400. A 200 with an error field is forbidden.

## Dependencies

[api-design-standards](api-design-standards.md).

## Acceptance criteria

- Snapshot tests assert the error body shape for each code.
- A grep of handlers shows no `StatusCode::OK` on an `Err` path.
- No error response contains a newline-separated stack.

## Related documents

- [api-errors](../05-api/api-errors.md)
- [frontend-error-handling](../04-frontend/frontend-error-handling.md)
