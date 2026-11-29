# ADR-014: OpenTelemetry for traces, metrics and logs

## Status

Accepted — 2026-11-28.

## Context

Five services in three languages-of-deployment (one Rust codebase, one React app) need correlated traces, structured logs and metrics. Vendor-specific SDKs would couple instrumentation to the backend.

## Decision

Instrument with OpenTelemetry: OTLP/HTTP export from Rust services, W3C trace context propagation, JSON structured logs to stdout shipped by the platform, vendor-neutral attribute names. Backend is Better Stack (OTLP ingest); switching backends changes only the endpoint.

## Rationale

- Vendor neutrality: one env var change to move backends.
- Unified trace/log/metric correlation via `trace_id`.
- Rust ecosystem support (tracing + tracing-opentelemetry) is mature.
- Sampling is configurable without code changes.

## Consequences

| Positive | Negative |
| --- | --- |
| Portable instrumentation | extra dependencies and config surface |
| Correlated evidence for incidents | volume cost needs sampling discipline |
| Consistent attribute conventions | exporter failures must never block requests |

Rules: export is fire-and-forget with a bounded queue; orchestrator spans sampled at 100 %; no PII in attributes.

Rejected: vendor SDKs (lock-in), logging-only (no causal chains across outbox), self-hosted collector (unnecessary at this scale).

## Related

- [opentelemetry-architecture](../09-observability/opentelemetry-architecture.md)
- [opentelemetry-integration](../07-integrations/opentelemetry-integration.md)
