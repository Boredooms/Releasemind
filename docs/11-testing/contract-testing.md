# Contract Testing

## Purpose

Prevent drift between the Rust API, the TypeScript client and external provider payloads.

## Scope

Internal API contracts and provider adapters.

## Internal API contract

| Mechanism | Detail |
| --- | --- |
| Source of truth | Rust types with `schemars` derive |
| Generation | `cargo run --bin gen-openapi` → `docs/openapi/releasemind.v1.json` |
| Client types | `ts-rs` export → `packages/api-types` |
| CI check | regenerate and `git diff --exit-code`; drift fails the build |
| Response tests | every handler test asserts the serialized shape against the schema |

Rules:

- Adding a field is backward compatible; removing or renaming requires a version bump.
- `snake_case` on the wire everywhere, including JSON the frontend consumes.
- Nullability is explicit (`Option<T>` → nullable, not absent).

## Provider contracts

| Provider | Fixtures | Assertion |
| --- | --- | --- |
| Flagsmith | recorded JSON for GET project/features/environment | adapter parses into domain types; unknown fields ignored |
| GitHub | webhook payloads per event | enrichment extracts title/author/sha; missing fields tolerated |

Fixtures live in `tests/fixtures/providers/` and are labelled with the capture date and docs link. When a provider changes, the fixture is re-recorded and the adapter diff reviewed.

## Unverified-shape guard

Because Flagsmith endpoint shapes are documented but not live-verified in this repo, the adapter tests assert **our mapping**, and a `verification` test records which fields are `UNVERIFIED`. A live smoke test in staging (manual, per milestone) confirms them.

## Frontend schema usage

Zod schemas parse API responses at the boundary in development; in production a parse failure logs and renders an error state rather than crashing. Contract tests ensure the Zod schema and the generated types agree.

## Failure modes caught

| Drift | Caught by |
| --- | --- |
| Field renamed in Rust | generated types diff |
| Nullable made required | Zod parse test |
| Provider moved a field | fixture re-record + adapter test |
| Enum value added | exhaustive match compile error |

## Acceptance criteria

- CI fails on generated-code drift.
- Every adapter has fixtures.
- Enum additions break compilation, not runtime.

## Related documents

- [openapi-strategy](../05-api/openapi-strategy.md)
- [flagsmith-mock-testing](flagsmith-mock-testing.md)
