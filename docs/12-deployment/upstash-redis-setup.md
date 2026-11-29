# Upstash Redis Setup

## Purpose

Provision the Redis database used for rate limiting, locks and short-lived coordination.

## Scope

One database per environment.

## Steps

1. Create a Redis database in Upstash, region near the Render services, TLS enabled.
2. Copy the TLS URL (`rediss://default:<token>@<host>:<port>`) into `REDIS_URL`.
3. Enable eviction policy `noeviction` — we never want a silently evicted lock or counter; keys carry TTLs anyway.
4. Set a max memory appropriate to the plan; expected usage is < 20 MB at demo scale.
5. Verify from a service: `PING` with the Rust client and TLS.

## What is stored

| Key | Type | TTL | Purpose |
| --- | --- | --- | --- |
| `rl:{scope}:{id}:{window}` | counter | window + 60 s | rate limiting |
| `rl:tok:{scope}:{id}` | hash | 60 s | token bucket |
| `lock:relay:{env}` | string (SET NX) | 60 s, renewed | optional relay guard |
| `cache:jwks` | string | 12 h | JWKS cache |
| `cache:provider:{integration_id}` | string | 60 s | provider metadata cache |

Nothing authoritative lives in Redis. Losing the database costs at most a rate-limit reset.

## Failure behaviour

| Failure | Behaviour |
| --- | --- |
| Connection error | limiter falls back to in-process counters at 2× limits; alert |
| Slow (> 200 ms) | treated as unavailable after 2 timeouts |
| Data loss | no correctness impact; locks re-acquired |

Redis is deliberately **not** the job queue: jobs live in PostgreSQL ([background-processing](../03-backend/background-processing.md)).

## Verification

- `PING` over TLS succeeds from each service.
- Kill Redis in staging → API still serves, alert fires, limiter falls back.
- Key TTLs observed with `TTL`.

## Acceptance criteria

- TLS-only connection.
- No authoritative state in Redis.
- Fallback tested.

## Related documents

- [upstash-redis](../07-integrations/upstash-redis.md)
- [rate-limiting-security](../10-security/rate-limiting-security.md)
