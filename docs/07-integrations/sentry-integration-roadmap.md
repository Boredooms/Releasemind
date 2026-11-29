# Sentry Integration (Roadmap)

## Purpose

Record the planned error-tracking integration, why it is deferred, and the design constraints if it is added.

## Scope

Not implemented in v1. This document exists so no one assumes error tracking is already covered.

## Current state

v1 relies on:

- Structured JSON logs forwarded to Better Stack.
- OTel traces with error spans.
- Client-side error logging to the backend log sink (documented in [frontend-error-handling](../04-frontend/frontend-error-handling.md)).

Gap: no grouped error aggregation, no release-to-error correlation by stack trace, no alerting on new error signatures.

## Why deferred

| Reason | Detail |
| --- | --- |
| Scope | v1 focuses on release orchestration correctness, not application error analytics |
| Cost | another provider and plan |
| Privacy | stack traces can contain user data; would need scrubbing policy |
| Duplication | OTel error spans cover most debugging needs at demo scale |

## Planned design (if implemented)

| Aspect | Decision |
| --- | --- |
| Backend | `sentry` Rust crate with `apply_defaults`, DSN from env `SENTRY_DSN` |
| Frontend | `@sentry/react` with `tracesSampleRate` 0.1 and no session replay in v1 |
| Release tagging | `release` = `releasemind@<version>`, `environment` = `APP_ENV` |
| Scope isolation | one Sentry project per environment; org ids never sent as tags (cardinality + privacy) |
| Scrubbing | remove `authorization`, `cookie`, `token`; drop request bodies for mutations |
| Correlation | attach `request_id` and `trace_id` as tags for cross-referencing |
| Alerting | new issue → email; error spike → Better Stack rule |

## Acceptance criteria (when built)

- No PII in events (scrubbing test).
- Errors correlate with the OTel trace id.
- Sentry outage does not affect requests.

## Dependencies

[opentelemetry-integration](opentelemetry-integration.md).

## Related documents

- [observability-overview](../09-observability/observability-overview.md)
- [product-roadmap](../01-product/product-roadmap.md)
