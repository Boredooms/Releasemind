# Distributed Tracing

## Purpose

Define span structure, propagation and the spans that must exist for debugging release flows.

## Scope

Backend tracing (frontend tracing is roadmap).

## Propagation

W3C `traceparent`/`tracestate` on every inbound and outbound HTTP call. Outbox-driven work starts a new trace with a **span link** to the causing event (the original request has ended); `correlation_id` in the envelope ties the chain together.

## Required spans

| Span | Key attributes |
| --- | --- |
| `http.server` | route template, method, status class, org id |
| `orchestrator.command` | release id, stage percentage, action, result |
| `provider.call` | provider, operation, status, attempt |
| `db.transaction` | operation name (never SQL text) |
| `job.execute` | job type, attempt, outcome |
| `telemetry.ingest` | batch size, accepted, rejected |

## Attribute rules

- No release ids in span **names** (cardinality).
- No secrets, tokens, request bodies.
- `organization_id` allowed (bounded cardinality per deployment).
- Errors set `error=true` and `error.code` (stable code), not stack traces.

## Debugging a stuck stage

1. Find the release id.
2. Query traces for `orchestrator.command` with that release id.
3. Follow `provider.call` children for status and attempt.
4. If missing, check outbox lag and the `job.execute` spans for the relay.

Documented in [failure-runbooks](../14-operations/failure-runbooks.md).

## Sampling interaction

Errors are always retained; a 100 %-sampled orchestrator means stage issues are never invisible due to sampling.

## Testing

- Propagation test: request → orchestrator → provider mock, one trace id.
- Span link from outbox consumer to producer recorded.
- No PII attribute test.

## Dependencies

[opentelemetry-architecture](opentelemetry-architecture.md).

## Acceptance criteria

- All required spans emitted.
- Trace links to `correlation_id` documented in the UI's operation drawer.
- Attribute audit passes.

## Related documents

- [service-metrics](service-metrics.md)
