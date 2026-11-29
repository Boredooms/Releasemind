# API Errors

## Purpose

Provide the complete, stable error code catalogue so clients, tests and support share one vocabulary.

## Scope

Public and internal API error codes. Shape and mapping rules in [error-handling](../03-backend/error-handling.md).

## Envelope

```json
{ "error": { "code": "release.invalid_transition", "message": "Release cannot advance from 'paused'.",
  "details": [{ "field": "status", "issue": "expected 'running'" }],
  "request_id": "01JF8Z…", "retryable": false } }
```

## Codes

### Authentication (401)

| Code | Meaning | Retryable |
| --- | --- | --- |
| `auth.missing_token` | no Authorization header | no |
| `auth.invalid_token` | malformed / bad signature | no |
| `auth.token_expired` | expired JWT | refresh |
| `auth.invalid_issuer` | wrong `iss` | no |
| `auth.invalid_authorized_party` | wrong `azp` | no |
| `auth.jwks_unavailable` | JWKS fetch failed | yes |

### Authorisation (403 / 404)

| Code | HTTP | Meaning |
| --- | --- | --- |
| `authz.forbidden` | 403 | role lacks a permission |
| `org.not_member` | 403 | authenticated, not in org |
| `org.context_required` | 400 | multi-org without header |
| `approval.self_approval_forbidden` | 403 | requester cannot approve |
| `audit.export_disabled` | 403 | org setting off |
| `telemetry.key_scope` | 403 | key used outside its project |
| `resource.not_found` | 404 | missing or not visible |

### Validation (422 / 400)

| Code | HTTP | Meaning |
| --- | --- | --- |
| `validation.failed` | 422 | field errors in `details` |
| `validation.unknown_field` | 422 | unexpected field |
| `validation.invalid_cursor` | 422 | cursor malformed |
| `validation.unknown_filter` | 422 | unsupported filter param |
| `release.invalid_stages` | 422 | stage ordering/terminal rule |
| `release.feature_required` | 422 | no feature selected |
| `release.environment_unmapped` | 422 | environment not mapped |
| `policy.invalid_threshold` | 422 | threshold out of range |
| `payload.too_large` | 413 | body > limit |

### State and conflict (409)

| Code | Meaning |
| --- | --- |
| `release.invalid_transition` | state machine rejects the command |
| `release.evidence_insufficient` | decision not `PASS` or no window |
| `release.concurrent_modification` | optimistic guard failed |
| `release.already_killed` | kill switch already active |
| `approval.expired` | TTL passed |
| `approval.already_consumed` | single-use violated |
| `approval.already_decided` | decided by another actor |
| `approval.stage_mismatch` | target percentage changed |
| `approval.no_approver` | no eligible approver exists |
| `resource.conflict` | unique violation |
| `idempotency.key_reuse` | same key, different body |
| `idempotency.in_progress` | concurrent request |
| `verification.mismatch` | read-back differs |
| `org.last_owner` | cannot remove last owner |
| `integration.already_connected` | duplicate connection |

### Integration (429 / 502 / 503 / 504)

| Code | HTTP | Meaning |
| --- | --- | --- |
| `integration.invalid_credentials` | 502 | provider rejected token |
| `integration.unavailable` | 503 | provider unreachable |
| `integration.timeout` | 504 | provider timeout |
| `integration.rate_limited` | 429 | provider throttled |
| `integration.resource_missing` | 502 | mapped feature/segment gone |
| `integration.drift_detected` | 409 | desired ≠ observed at command time |

### Telemetry

| Code | HTTP | Meaning |
| --- | --- | --- |
| `telemetry.invalid_key` | 401 | unknown key |
| `telemetry.key_revoked` | 401 | revoked key |
| `telemetry.invalid_schema` | 422 | event shape invalid |
| `telemetry.stale_event` | 422 | timestamp outside window |
| `telemetry.unknown_release` | 202 | stored unattributed |
| `telemetry.project_inactive` | 403 | project disabled |
| `telemetry.unavailable` | 503 | engine cannot accept |

### System

| Code | HTTP | Meaning |
| --- | --- | --- |
| `db.unavailable` | 503 | database unreachable |
| `service.unavailable` | 503 | dependency down |
| `internal.error` | 500 | unexpected |
| `internal.stale_request` | 401 | internal timestamp skew |
| `internal.invalid_signature` | 401 | HMAC mismatch |
| `internal.forbidden_caller` | 403 | service not allowlisted |

## Stability rule

Codes are part of the contract. Renaming requires an API version bump. Adding codes is additive.

## Client handling requirement

Clients MUST switch on `code`, never on `message`. Message text may change.

## Dependencies

[error-handling](../03-backend/error-handling.md).

## Acceptance criteria

- Every code has a snapshot test of the envelope.
- The code list here equals the Rust enum's serialised values (parity test).
- No 500 response lacks `request_id`.

## Related documents

- [frontend-error-handling](../04-frontend/frontend-error-handling.md)
- [testing scenarios](../11-testing/testing-strategy.md)
