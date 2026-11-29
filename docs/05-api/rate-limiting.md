# Rate Limiting

## Purpose

Define limits per credential and endpoint so abuse, runaway clients and accidental loops cannot degrade the platform.

## Scope

Public APIs. Provider-side limits are documented in [integrations-overview](../07-integrations/integrations-overview.md).

## Limits

| Surface | Bucket | Limit | Burst |
| --- | --- | --- | --- |
| Management reads (JWT) | per user | 120/min | 240 |
| Management writes (JWT) | per user | 60/min | 120 |
| Commands (start/advance/rollback/approve) | per user | 20/min | 40 |
| Telemetry ingest (API key) | per key | 600/min | 1 200 |
| Telemetry ingest | per organisation | 3 000/min | 6 000 |
| Webhooks (GitHub) | per installation | 120/min | 240 |
| Webhooks | global per instance | 1 000/min | 2 000 |
| Auth-protected unauth requests | per IP | 60/min | 120 |
| Export endpoints | per user | 5/min | 5 |
| Internal endpoints | per caller service | 600/min | 1 200 |

## Implementation

- Redis token bucket keyed `rm:{env}:rl:{scope}:{id}` with `INCR` + `EXPIRE` on fixed windows, or sliding-window script for burst accuracy.
- Fallback when Redis unavailable: in-process GCRA bucket, limits halved to account for multiple instances.
- Cost weight: list endpoints count 1; export counts 10; telemetry batch counts `ceil(events/50)`.

## Headers

```http
X-RateLimit-Limit: 600
X-RateLimit-Remaining: 512
X-RateLimit-Reset: 1765000060
Retry-After: 12
```

On `429`:

```json
{ "error": { "code": "rate_limited", "message": "Too many requests.", "retryable": true, "details": [{ "field": "scope", "issue": "telemetry_key" }] } }
```

Note: `rate_limited` is the HTTP-layer code; provider throttling uses `integration.rate_limited`.

## Never-limited

`/health/live`, `/health/ready`. They are cheap and required for platform operation.

## Client behaviour

- Respect `Retry-After`; never retry in a tight loop.
- The web app disables the offending control and shows a countdown.
- Telemetry SDKs buffer and back off exponentially.

## Monitoring

| Metric | Alert |
| --- | --- |
| `rate_limit_rejections_total{scope}` | sudden spike (> 10× baseline) |
| `rate_limit_redis_fallback_active` | any sustained period |

## Dependencies

[api-design-standards](../03-backend/api-design-standards.md).

## Acceptance criteria

- Each limit enforced in tests (burst then 429).
- Redis outage degrades to in-process without failing requests.
- Health endpoints unaffected by limits.

## Related documents

- [rate-limiting-security](../10-security/rate-limiting-security.md)
- [upstash-redis](../07-integrations/upstash-redis.md)
