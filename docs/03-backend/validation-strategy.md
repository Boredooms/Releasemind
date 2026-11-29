# Validation Strategy

## Purpose

Specify where validation happens, what each layer validates, and the exact rules for core payloads.

## Scope

Request and domain validation. Business policy rules are in [rollout-policy](../08-release-management/rollout-policy.md).

## Layers

| Layer | Validates | Tool |
| --- | --- | --- |
| Transport | size, content type, JSON shape | Axum extractors + `serde(deny_unknown_fields)` |
| Schema | required, types, ranges, formats | `validator` derive or explicit checks |
| Authorisation | scope, permission | extractor |
| Domain | invariants (stage ordering, transitions) | `domain` constructors returning `Result` |
| Database | uniqueness, FK, checks | constraints |

Rule: validation is duplicated at the client for UX only; the server is authoritative.

## Core rules

### Release creation

| Field | Rule | Code |
| --- | --- | --- |
| `name` | 3–120 chars, trimmed, no control chars | `validation.failed` |
| `environment` | must match a mapped Flagsmith environment | `release.environment_unmapped` |
| `feature_keys` | 1–10, each existing in project mapping | `release.feature_required` |
| `stages` | 1–8, integers, strictly ascending, last = 100 | `release.invalid_stages` |
| `window_seconds` | 60–86400, multiple of 60 | `validation.failed` |
| `policy` | thresholds within bounds (below) | `policy.invalid_threshold` |

### Policy thresholds

| Field | Range | Default |
| --- | --- | --- |
| `max_payment_failure_rate` | 0.0–100.0 (%) | 1.5 |
| `max_error_rate` | 0.0–100.0 (%) | 2.0 |
| `max_p95_latency_ms` | 1–600 000 | 500 |
| `minimum_sample_count` | 0–1 000 000 | 100 |
| `approval_required_for_every_stage` | bool | true |
| `auto_advance` | bool | false |
| `approval_ttl_seconds` | 300–604800 | 86400 |
| `rollback_requires_approval` | bool | true |

Cross-field: `auto_advance = true` requires `approval_required_for_every_stage = false` and is rejected when any guardrail is marked protected.

### Commands

| Command | Precondition | Code on failure |
| --- | --- | --- |
| start | `status ∈ {ready}` | `release.invalid_transition` |
| advance | stage `active`, decision `PASS` | `release.evidence_insufficient` |
| pause | `status ∈ {running, awaiting_approval}` | `release.invalid_transition` |
| resume | `status = paused` and not `rolled_back` | `release.invalid_transition` |
| rollback | `status ∈ {running, paused, awaiting_approval}` | `release.invalid_transition` |
| kill | `release.kill_switch = false` | `release.already_killed` |

### Approval decision

- Actor must differ from requester unless `allow_self_approval`.
- Approval not expired at decision time (server clock).
- Approval status `pending`.
- Target percentage equals the stage percentage at decision time (guards against edited stages).

## Telemetry validation

See [telemetry-engine-service](telemetry-engine-service.md). Invalid events are rejected individually and counted.

## Query parameter validation

- `limit` 1–200 (500 for timeline), integer.
- Unknown filters → `422 unknown_filter`.
- Invalid cursor → `422 invalid_cursor` (never silently restart pagination).

## Error aggregation

Return **all** field errors in one response, not the first:

```json
{ "error": { "code": "validation.failed", "details": [
  { "field": "stages", "issue": "must end at 100" },
  { "field": "window_seconds", "issue": "must be multiple of 60" } ] } }
```

## Shared types

Client and server agree on shapes through `crates/domain` DTOs and generated TypeScript types (see [openapi-strategy](../05-api/openapi-strategy.md)). Zod schemas in the frontend mirror server rules; a mismatch is caught by contract tests.

## Dependencies

[api-design-standards](api-design-standards.md).

## Acceptance criteria

- Each rule in the tables has a unit test with a valid and an invalid case.
- Unknown JSON fields are rejected.
- Cross-field policy rules tested including the `auto_advance` conflict.

## Related documents

- [api-errors](../05-api/api-errors.md)
- [frontend-api-integration](../04-frontend/frontend-api-integration.md)
