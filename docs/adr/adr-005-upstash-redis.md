# ADR-005: Upstash Redis for rate limiting and ephemeral coordination

## Status

Accepted — 2026-11-28.

## Context

Rate limiting needs shared counters across instances; JWKS and provider metadata need short caches; relay leadership needs a fast guard. None of this is authoritative data.

## Decision

Use Upstash Redis (TLS) for: rate-limit counters, token buckets, JWKS cache, provider metadata cache, and an optional relay guard. Never for job queues or authoritative state.

## Rationale

- Serverless-friendly, TLS by default, per-request pricing.
- Keeps ephemeral state out of PostgreSQL (no bloat, no vacuum pressure).
- Fallback to in-process counters is acceptable because limits are protection, not correctness.

## Consequences

| Positive | Negative |
| --- | --- |
| Cheap shared counters | network hop per limited request |
| No ops burden | fallback weakens limits during outage |
| TTL-native | must enforce "no key without TTL" |

Rejected: PostgreSQL-backed rate limiting (write amplification on every request), in-memory only (no cross-instance limits), Redis as a job queue (would break outbox ordering and recovery — see ADR-009).

## Related

- [upstash-redis](../07-integrations/upstash-redis.md)
- [rate-limiting-security](../10-security/rate-limiting-security.md)
