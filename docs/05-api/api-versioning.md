# API Versioning

## Purpose

Define how the API evolves without breaking clients, and what constitutes a breaking change.

## Scope

Public HTTP API. Event schemas in [telemetry-event-contract](../09-observability/telemetry-event-contract.md).

## Scheme

- Path version: `/api/v1`. A breaking change requires `/api/v2` served in parallel.
- Additive changes ship inside `v1`.
- Event payloads carry `schema_version` independently.

## Breaking vs additive

| Change | Class |
| --- | --- |
| Add optional response field | additive |
| Add optional request field | additive |
| Add new route | additive |
| Add new enum value | **breaking for strict clients** — requires client tolerance rule |
| Rename/remove field | breaking |
| Change type (`string` → `number`) | breaking |
| Change status code for an existing outcome | breaking |
| Change default pagination size | breaking-ish (documented, requires notice) |
| Tighten validation | breaking |

Enum tolerance rule: clients MUST treat unknown enum values as `unknown` and render generically. Documented in [frontend-error-handling](../04-frontend/frontend-error-handling.md). With this rule, adding an enum value is additive.

## Deprecation

1. Announce in `CHANGELOG` and the response headers:
   `Deprecation: true`, `Sunset: Wed, 01 Mar 2027 00:00:00 GMT`, `Link: <…/docs/deprecations>; rel="deprecation"`.
2. Keep the old behaviour for at least 90 days.
3. Telemetry: log deprecation hits with client `User-Agent` and org id.
4. Remove only after usage is 0 for 30 days.

## Compatibility commitments

| Client | Commitment |
| --- | --- |
| ReleaseMind web app | deployed with the API; no compatibility window needed |
| Customer telemetry SDKs | `v1` stable for 12 months after deprecation notice |
| GitHub App webhooks | GitHub retries; we never break signature handling |
| Scripts using API keys | documented in [api-keys screen](../04-frontend/screens/settings.md) |

## Version negotiation

No header negotiation. The path is explicit. `v2` will be introduced only when a breaking change is unavoidable, with an adapter layer in `crates/api` translating v1 → internal if needed.

## Database and version coupling

API version does not equal migration version. A migration may support both `v1` and `v2` shapes. Deprecating a column follows the expand/contract pattern in [migrations-strategy](../06-database/migrations-strategy.md).

## Documentation coupling

The OpenAPI file contains only the current versions served. Deprecated operations are marked `deprecated: true` with `x-sunset`. Parity script in [documentation-maintenance](../00-governance/documentation-maintenance.md) ensures routes documented here exist in the spec.

## Dependencies

[api-overview](api-overview.md).

## Acceptance criteria

- No breaking change merged without a new version or a documented tolerance rule.
- Deprecation headers present for any `deprecated: true` operation.
- `schema_version` bumps tested by contract tests.

## Related documents

- [documentation-versioning](../00-governance/documentation-versioning.md)
- [openapi-strategy](openapi-strategy.md)
