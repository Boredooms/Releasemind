# Service Metrics

## Purpose

Catalogue the platform metrics emitted by ReleaseMind services, with types and labels.

## Scope

Metrics about ReleaseMind itself.

## Catalogue

| Metric | Type | Labels | Purpose |
| --- | --- | --- | --- |
| `http_server_duration_seconds` | histogram | route, method, status_class | latency SLO |
| `http_requests_total` | counter | route, status_class | volume, error rate |
| `orchestrator_commands_total` | counter | action, result | command health |
| `command_duration_seconds` | histogram | action | latency |
| `provider_calls_total` | counter | provider, operation, result | dependency health |
| `provider_call_duration_seconds` | histogram | provider, operation | dependency latency |
| `verification_total` | counter | result | core correctness signal |
| `verification_duration_seconds` | histogram | result | verification budget |
| `outbox_lag_seconds` | gauge | queue | delivery health |
| `queue_lag_seconds` | gauge | queue | job health |
| `telemetry_events_total` | counter | source, result | ingest health |
| `window_close_lag_seconds` | gauge | — | evidence freshness |
| `drift_detected_total` | counter | class | configuration health |
| `rate_limit_rejections_total` | counter | scope | abuse/loops |
| `db_pool_in_use` | gauge | service | saturation |
| `redis_fallback_active` | gauge | service | degradation |

## Label cardinality rules

No user ids, no release ids, no UUIDs in labels. Route labels use templates (`/api/v1/releases/{id}`).

## Alert mapping

| Metric | Threshold |
| --- | --- |
| `outbox_lag_seconds` | > 60 warn, > 300 page |
| `verification_total{result="mismatch"}` | any 3 in 30 min |
| `provider_calls_total{result="error"}` rate | > 5 % in 5 min |
| `window_close_lag_seconds` | > 120 s |
| `db_pool_in_use` / max | > 0.9 for 2 min |

## Dashboards

One per area: API, orchestrator, telemetry, dependencies. Each panel names the metric and the SLO line.

## Testing

Unit test asserts each metric is registered and incremented on the corresponding path (at least one per service).

## Dependencies

[opentelemetry-integration](../07-integrations/opentelemetry-integration.md).

## Acceptance criteria

- Every metric here exists in code.
- No high-cardinality label (audit).
- Alerts reference real metric names.

## Related documents

- [alerting](alerting.md)
