# Documentation Versioning

## Purpose

Define how specifications evolve, how breaking specification changes are signalled, and how the documentation version maps to API and database versions.

## Scope

Covers document revisions, API versions (`v1`), event schema versions, SQLx migration versions and the compatibility matrix between them. Does not cover product release versioning (see [product-roadmap](../01-product/product-roadmap.md)).

## Architectural context

Three independent version axes exist and MUST NOT be conflated:

| Axis | Scheme | Owner document |
| --- | --- | --- |
| Public HTTP API | `/api/v1`, breaking changes require `/api/v2` | [api-versioning](../05-api/api-versioning.md) |
| Event contracts | `event_type` + `schema_version` integer in the envelope | [telemetry-event-contract](../09-observability/telemetry-event-contract.md) |
| Database schema | SQLx timestamped migrations, forward-only | [migrations-strategy](../06-database/migrations-strategy.md) |
| Specification documents | `docs-<YYYY.MM.DD>` tag + ADR references | this document |

## Specification change classes

| Class | Example | Process |
| --- | --- | --- |
| Editorial | typo, link fix | direct commit |
| Clarifying | added acceptance criterion, extra example | direct commit, note in PR |
| Material | new table, new endpoint, changed state transition | ADR or ADR amendment + review by architecture owner |
| Breaking | rename of API field, changed enum value, dropped column | new ADR superseding the old one; migration plan required |

A material change MUST update every dependent document in the same change set. The dependent map is maintained in [dependency-map](../15-implementation/dependency-map.md).

## Document header practice

Frozen sections are marked with an HTML comment:

```text
<!-- frozen: 2026-11-28, ADR-016 -->
```

Editing a frozen section requires an ADR reference in the same commit message.

## Deprecation

1. Mark the document or section `Status: deprecated` and link the replacement.
2. Keep the file for one minor cycle so external links resolve.
3. Remove only with an ADR and an index update.

## Verification of version drift

CI (specified in [github-actions-ci](../12-deployment/github-actions-ci.md)) runs:

- `scripts/check-doc-links.sh` — relative links resolve.
- `scripts/check-api-parity.sh` — every route in [release-api](../05-api/release-api.md) and siblings exists in `openapi/releasemind-v1.yaml`.
- `scripts/check-env-parity.sh` — every variable referenced in code appears in the env table of [render-environment-variables](../12-deployment/render-environment-variables.md) or [vercel-environment-variables](../12-deployment/vercel-environment-variables.md), and every documented variable is read somewhere.

> The scripts are specified but not yet written; implementation is part of milestone M0 in [milestone-plan](../15-implementation/milestone-plan.md).

## Dependencies

[documentation-standards](documentation-standards.md).

## Acceptance criteria

- Every breaking specification change references a superseding ADR.
- API parity and env parity checks exist in CI before the first backend commit lands.
- No document is edited into a state that contradicts a current ADR.

## Related documents

- [architecture-decision-process](architecture-decision-process.md)
- [api-versioning](../05-api/api-versioning.md)
- [migrations-strategy](../06-database/migrations-strategy.md)
