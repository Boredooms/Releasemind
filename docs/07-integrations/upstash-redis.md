# Upstash Redis

## Purpose

Define what Redis is used for, how it is configured and how the system behaves when it is unavailable.

## Scope

Caching, rate limiting and ephemeral coordination. Never durable state.

## Usage

| Purpose | Key pattern | TTL |
| --- | --- | --- |
| Rate limiting | `rm:{env}:rl:{scope}:{id}` | window length |
| Flags cache | `rm:{env}:cache:flags:{integration_id}` | 300 s |
| Release read cache | `rm:{env}:cache:release:{release_id}` | 10 s |
| Maintenance leader | `rm:{env}:leader:maintenance` | 30 s, renewed |
| Window-closer leader | `rm:{env}:leader:windows` | 30 s |
| Short-lived locks | `rm:{env}:lock:{resource}` | 15 s |
| Idempotency fast-path | `rm:{env}:idem:{org}:{endpoint}:{key}` | 24 h (DB is authoritative) |

Rules:

1. Every key has a TTL. No unbounded keys.
2. Every key includes the environment prefix and, for tenant data, the organisation id.
3. Redis is never the only record of anything: a flush must not lose a transition, approval or event.

## Connection

| Variable | Value |
| --- | --- |
| `REDIS_URL` | `rediss://default:<password>@<host>:<port>` (TLS required outside local) |

Rust client: `redis` crate with `tokio-comp` and `tls-rustls` features. Configuration:

- connection timeout 2 s, command timeout 1 s
- pool of 4 multiplexed connections
- no blocking commands
- reconnect with backoff, max 3 s, then mark cache unavailable

> **UNVERIFIED:** Upstash free-tier command limits and max connections per database are plan-specific. Confirm at <https://upstash.com/docs>. ReleaseMind treats command limits as finite and keeps per-request Redis usage to ≤ 3 commands.

## Region

Choose the region closest to the backend (same continent as the PostgreSQL primary and Render region) to keep Redis latency < 5 ms. Cross-region Redis would add latency to every request and is not acceptable for rate limiting.

## Failure behaviour (degraded mode)

| Feature | Redis down |
| --- | --- |
| Rate limiting | in-process GCRA bucket, limits halved |
| Cache | miss → direct DB/provider read |
| Leader election | Postgres advisory lock |
| Locks | Postgres advisory lock |
| Idempotency | DB table only (already authoritative) |
| Readiness | stays ready, `degraded: true` |

The system must pass the full test suite with Redis stopped (test profile `no-redis`).

## Eviction and persistence

Upstash typically runs with eviction enabled and no persistence guarantees.

> **UNVERIFIED:** eviction policy and persistence options depend on the plan/configuration. ReleaseMind assumes `volatile-lru`-like behaviour and never stores anything it cannot recompute.

## Security

- TLS-only outside local (`rediss://`).
- Password in env only; never in code or URLs committed to the repo.
- Keys contain ids, never emails or tokens.
- No `KEYS` or `SCAN` in request paths (use `SCAN` only in ops scripts with small counts).

## Commands used

`SET`, `GET`, `DEL`, `INCR`, `EXPIRE`, `SET NX PX`, `EVAL` (small Lua for token bucket), `MGET`. No pub/sub, no streams, no keyspace notifications.

## Observability

| Metric | Alert |
| --- | --- |
| `redis_command_duration_seconds` p95 | > 20 ms |
| `redis_errors_total` | > 10/min |
| `redis_fallback_active` | any sustained period |

## Testing

- Unit tests with a local Redis container.
- Integration test with Redis stopped: rate limiting falls back, locks use Postgres, all flows pass.
- Key pattern test asserts env and org prefixes.

## Dependencies

[config-management](../03-backend/configuration-management.md).

## Acceptance criteria

- No code path requires Redis for correctness.
- All keys have TTLs (audited by a test scanning key builders).
- TLS enforced in non-local config.

## Related documents

- [ADR-005](../adr/adr-005-upstash-redis.md)
- [redis-operations](../14-operations/redis-operations.md)
