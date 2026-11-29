# Redis Operations

## Purpose

Define Redis care, given that it is non-authoritative but security-relevant.

## Scope

Upstash Redis.

## What to watch

| Metric | Healthy | Meaning |
| --- | --- | --- |
| Memory | < 50 % of plan | key growth or missing TTLs |
| Command rate | < 50 % of plan limit | hot loop |
| Latency p95 | < 20 ms | network/region issue |
| Evictions | 0 | `noeviction` policy set |
| Errors | 0 | TLS/credential issue |

## Common issues

| Symptom | Cause | Action |
| --- | --- | --- |
| Memory growing | key without TTL | find the pattern, add TTL, delete stale keys |
| Latency spikes | region mismatch | co-locate with Render region |
| `WRONGPASS` | rotated token | update `REDIS_URL` and redeploy |
| Fallback always active | connection pool misconfig | check TLS and DNS |
| Counter resets | eviction or flush | harmless; limits reset once |

## Key hygiene

Every key has a TTL. A key without a TTL is a bug. Review key patterns monthly with `SCAN` (never `KEYS` in production).

## Flush procedure

`FLUSHDB` only in staging, and only with a stated reason: it resets rate limits and locks. In production, prefer deleting specific prefixes.

## Scaling

Upstash scales by plan. Because keys are small and TTL-bound, growth is bounded; a plan upgrade is the fix, not sharding.

## Failure drill

Stop Redis in staging: confirm the limiter falls back, requests succeed, alert fires, and recovery clears the fallback flag.

## Acceptance criteria

- No key without a TTL.
- Fallback drill passed.
- Eviction policy `noeviction` verified.

## Related documents

- [upstash-redis-setup](../12-deployment/upstash-redis-setup.md)
- [upstash-redis](../07-integrations/upstash-redis.md)
