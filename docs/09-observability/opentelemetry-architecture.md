# OpenTelemetry Architecture

## Purpose

Show how telemetry flows from services to the backend, including sampling, batching and failure behaviour.

## Scope

Architecture view. Configuration detail in [opentelemetry-integration](../07-integrations/opentelemetry-integration.md).

## Flow

```mermaid
flowchart LR
  A[Service] -->|OTLP/HTTP| B[OTel backend / collector]
  B --> C[Traces]
  B --> D[Metrics]
  A -->|stdout JSON| E[Log shipper]
  E --> F[Better Stack logs]
```

There is no self-hosted collector in v1: services export directly over OTLP with batching. If a collector is added later, only `OTEL_EXPORTER_OTLP_ENDPOINT` changes.

## Batching and limits

| Setting | Value |
| --- | --- |
| Batch size | 512 spans |
| Batch timeout | 5 s |
| Queue size | 2 048 spans |
| Export timeout | 10 s |
| Retry | 3, exponential |

On overflow the oldest spans are dropped (documented, not silent: a counter increments).

## Sampling

Head-based parent-based ratio: 10 % production, 100 % for orchestrator commands and all errors (tail-flagging via a second exporter pipeline when supported; otherwise a dedicated sampler for the orchestrator service). The orchestrator runs at 100 % because its volume is low and its spans are the audit-critical path.

## Shutdown

Exporter is flushed for up to 5 s on SIGTERM before exit; failure to flush is logged at `warn`, never blocks shutdown.

## Testing

- Trace propagation across HTTP and outbox (span link) verified.
- Collector unreachable: requests succeed, spans dropped, counter increments.
- Sampling ratio verified over 1 000 requests within tolerance.

## Dependencies

[distributed-tracing](distributed-tracing.md).

## Acceptance criteria

- No request path depends on export success.
- Orchestrator spans always sampled.
- Drop counter visible.

## Related documents

- [ADR-014](../adr/adr-014-opentelemetry.md)
- [observability-cost-control](observability-cost-control.md)
