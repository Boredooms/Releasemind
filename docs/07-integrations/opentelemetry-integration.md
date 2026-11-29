# OpenTelemetry Integration

## Purpose

Define instrumentation: traces, metrics, logs correlation, propagation and export configuration.

## Scope

Backend and frontend instrumentation. Dashboards/alerts in [09-observability](../09-observability/observability-overview.md).

## Strategy

OpenTelemetry SDK in Rust, OTLP over HTTP/protobuf to a collector endpoint (Better Stack or any OTLP-compatible backend). Vendor-neutral: changing the backend is an env change ([ADR-014](../adr/adr-014-opentelemetry.md)).

## Resources

Every service sets:

```text
service.name            = control-plane | integration-ingress | telemetry-engine | release-orchestrator | maintenance-worker
service.version         = CARGO_PKG_VERSION
service.instance.id     = hostname + pid
deployment.environment  = local | staging | production
```

Resource attributes are set once at startup and never mutated.

## Spans

| Span | Attributes | Where |
| --- | --- | --- |
| `http.server` (Tower layer) | `http.method`, `route`, `status_code`, `org.id` | all web services |
| `orchestrator.command` | `release.id`, `stage.percentage`, `decision`, `result` | orchestrator |
| `provider.call` | `provider`, `operation`, `status`, `retry_count` | integrations |
| `db.query` (sqlx layer) | `db.operation`, `db.table` (never the SQL text with parameters) | all |
| `job.execute` | `job.type`, `attempt` | maintenance |
| `telemetry.ingest` | `event_count`, `rejected`, `duplicate` | telemetry engine |

Span names are low-cardinality; ids go in attributes, never in names.

## Context propagation

- Inbound: `traceparent` / `tracestate` headers (W3C).
- Outbound HTTP: inject W3C headers into provider calls and internal calls.
- Async: correlation id travels in the event envelope; workers start a new trace linked to the causing span via `causation_id` and a span link (not a child, because the causal request has ended).

Frontend: the SPA generates a `X-Request-Id` and passes `traceparent` when the OTel web SDK is enabled (roadmap; v1 sends only `X-Request-Id`).

## Sampling

| Environment | Head sample | Tail (errors) |
| --- | --- | --- |
| local | 100 % | — |
| staging | 50 % | keep all errors |
| production | 10 % | keep all 5xx and all orchestration commands |

Orchestration commands are always sampled at 100 % because they are the audit-critical path; volume is low.

## Metrics

Instruments:

| Metric | Type | Labels |
| --- | --- | --- |
| `http_server_duration_seconds` | histogram | route, method, status_class |
| `orchestrator_commands_total` | counter | result |
| `provider_calls_total` | counter | provider, result |
| `verification_duration_seconds` | histogram | result |
| `outbox_lag_seconds` | gauge | queue |
| `telemetry_events_total` | counter | source |
| `queue_lag_seconds` | gauge | queue |

Label cardinality rules: no user ids, no release ids in metric labels (use traces/logs for that).

## Logs

Structured JSON to stdout; the platform forwards to Better Stack. Fields: `timestamp`, `level`, `service`, `trace_id`, `span_id`, `msg`, plus context fields. Logs correlate with traces through `trace_id`.

## Export configuration

| Variable | Purpose |
| --- | --- |
| `OTEL_EXPORTER_OTLP_ENDPOINT` | collector URL |
| `OTEL_EXPORTER_OTLP_HEADERS` | auth header (secret) |
| `OTEL_SERVICE_NAME` | overrides resource name |
| `OTEL_TRACES_SAMPLER` | `parentbased_traceidratio` |
| `OTEL_TRACES_SAMPLER_ARG` | ratio value |

Exporter: batch processor (max 512 spans, 5 s), 10 s timeout, retry 3. Export failure never blocks requests; buffers are bounded (10 MB) and drop oldest.

## Cost control

See [observability-cost-control](../09-observability/observability-cost-control.md): 10 % head sampling, no high-cardinality metrics, log-level `info` in production, `debug` only via temporary env change.

## Testing

- Trace propagation test: HTTP → orchestrator → provider mock shows one trace with a span link.
- Metrics test: a command increments `orchestrator_commands_total`.
- Export failure test: collector down, requests still succeed.

## Dependencies

[observability-overview](../09-observability/observability-overview.md).

## Acceptance criteria

- Every service emits `http.server` spans and the metrics above.
- No secret or PII in span attributes.
- Sampling ratios match configuration per environment.

## Related documents

- [structured-logging](../09-observability/structured-logging.md)
- [distributed-tracing](../09-observability/distributed-tracing.md)
