# OpenAPI Strategy

## Purpose

Define how the API contract is authored, validated, versioned and used to generate client and server types.

## Scope

`openapi/releasemind-v1.yaml` and tooling. Route bodies live in the sibling API documents.

## Source of truth

The OpenAPI document is generated **from the Rust router** using `utoipa` annotations on handlers, then committed. Hand-written YAML is forbidden because it drifts.

Pipeline:

```text
handlers (utoipa) → cargo test --features openapi → openapi/releasemind-v1.yaml
→ openapi-typescript → apps/web/src/types/api.d.ts
```

A CI job regenerates both and fails on diff, so documentation, server and client cannot diverge silently.

## Document structure

| Section | Contents |
| --- | --- |
| `info` | title, version `1.0.0`, description linking to `docs/05-api/api-overview.md` |
| `servers` | production, staging, local |
| `security` | `bearerAuth` (JWT), `apiKeyAuth` (telemetry) |
| `components.schemas` | domain objects with explicit `required` and `nullable` |
| `components.responses` | shared errors: `NotFound`, `Forbidden`, `ValidationFailed`, `RateLimited` |
| `paths` | grouped by tags: identity, projects, releases, telemetry, approvals, integrations, audit, incidents |

## Schema rules

- `additionalProperties: false` on request bodies (matches server rejection of unknown fields).
- Enums listed explicitly; clients must tolerate unknown values ([api-versioning](api-versioning.md)).
- All `id` fields `format: uuid`.
- Timestamps `format: date-time` with UTC examples.
- Money/percentages typed as `number` with `minimum`/`maximum` and `description` stating the unit.
- No `oneOf` where a discriminator field is possible; use `discriminator` for polymorphic events.

## Examples

Each operation includes at least one request and one response example. Examples are validated against the schema in CI (`openapi-examples-validator`).

## Errors in the spec

Every operation declares the error responses it can return, referencing shared components. A handler returning a code not declared in the spec is a test failure (route-level mapping table generated from the Rust error enum).

## Deprecation

`deprecated: true` plus `x-sunset` ISO date. Deprecated operations remain in the document until removed with a version bump.

## Documentation parity

`scripts/check-api-parity.sh` compares:

1. Paths in the YAML vs route tables in `docs/05-api/*.md`.
2. Request fields vs the validation rules table in [validation-strategy](../03-backend/validation-strategy.md).

Mismatch fails CI. Implemented in milestone M0.

## Client generation

- `openapi-typescript` for types only; no generated runtime client (we keep control of auth, errors and idempotency).
- Types are wrapped by hand-written resource functions in `lib/api`.

## What the spec does not cover

- Provider APIs (Flagsmith, GitHub, Clerk) — documented separately, never duplicated.
- Webhook payload shapes (GitHub-owned) — documented by reference.
- Internal endpoints — excluded from the public document.

## Acceptance criteria

- Regeneration produces no diff on a clean checkout.
- Every operation has a permission note via `x-permission` extension.
- Examples validate against schemas.

## Related documents

- [api-overview](api-overview.md)
- [documentation-versioning](../00-governance/documentation-versioning.md)
