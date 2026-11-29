# Structured Logging

## Purpose

Standardise log output so it is queryable, safe and useful during incidents.

## Scope

All services' logs.

## Format

One JSON object per line to stdout:

```json
{ "ts":"2026-11-29T12:04:31.123Z","level":"info","service":"release-orchestrator",
  "msg":"stage verified","trace_id":"…","span_id":"…","organization_id":"…",
  "release_id":"…","stage_id":"…","percentage":10,"result":"match" }
```

## Levels

| Level | Use | Example |
| --- | --- | --- |
| `error` | actionable failure | provider failure after retries |
| `warn` | degraded but working | redis fallback active |
| `info` | state changes | release started, stage verified |
| `debug` | developer detail (off in prod) | validation branch |
| `trace` | never in prod | — |

## Field rules

| Rule | Detail |
| --- | --- |
| `msg` is a short constant-ish phrase | enables grouping |
| Ids are fields, not interpolated | queryable |
| No secrets | redaction filter on key names |
| No request bodies for mutations | privacy + size |
| Errors include `error_code` | stable, matches API codes |
| Max 2 KB per line | truncate with `truncated: true` |

## Correlation

`trace_id`/`span_id` from OTel; `correlation_id` for outbox-driven flows; `request_id` for user-initiated requests.

## Redaction

A layer scrubs any key matching `(?i)(token|secret|password|authorization|cookie|key)$` and any value matching a 32+ char base64 pattern. Tested with a fixture log line.

## Volume targets

| Service | Production target |
| --- | --- |
| control-plane | < 200 MB/month |
| orchestrator | < 150 MB/month |
| telemetry-engine | < 100 MB/month (aggregate only, no per-event logs) |
| ingress | < 50 MB/month (no payload logging) |
| maintenance | < 50 MB/month |

Telemetry ingest must not log per-event lines: that would exceed volume and leak data.

## Query examples

- Failures for a release: `release_id:"…" level:error`
- Verification issues: `msg:"verification" result:"mismatch"`
- Outbox lag: `msg:"outbox lag" lag_seconds:>60`

## Testing

- Redaction test.
- Schema test asserting required fields on a sample line.
- No `println!` in code (clippy deny).

## Dependencies

[opentelemetry-integration](../07-integrations/opentelemetry-integration.md).

## Acceptance criteria

- Every log line parses as JSON.
- No secret appears in logs (scanner).
- Volume within targets.

## Related documents

- [incident-response](incident-response.md)
