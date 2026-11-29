# ADR-003: Axum as the HTTP framework

## Status

Accepted — 2026-11-28.

## Context

Services need typed routing, extractors for auth and tenancy, Tower middleware (tracing, limits, CORS), and first-class Tokio integration.

## Decision

Use Axum 0.7+ with Tower/Tower-HTTP middleware and SQLx for data access.

## Rationale

- Extractor model lets authorisation be a type (`OrganizationScope`), so a handler cannot be written without it.
- Tower middleware ecosystem covers tracing, timeouts, body limits, CORS.
- `oneshot` testing is straightforward with a real router.
- Actively maintained, aligned with Tokio.

## Consequences

| Positive | Negative |
| --- | --- |
| Compile-time authorisation ergonomics | extractor ordering pitfalls (body last) |
| Good observability integration | fewer batteries than Actix (we add our own) |
| Small runtime footprint | breaking changes between minor versions require care |

Rejected: Actix Web (performance is not the constraint; extractor model less ergonomic for our scope pattern), Poem/Salvo (smaller ecosystem), Rocket (less flexible for custom extractors).

## Related

- [api-design-standards](../03-backend/api-design-standards.md)
- [ADR-001](adr-001-rust-backend.md)
