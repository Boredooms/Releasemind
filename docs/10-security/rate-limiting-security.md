# Rate Limiting (Security View)

## Purpose

Explain rate limiting as an abuse control, complementing the API mechanics in [rate-limiting](../05-api/rate-limiting.md).

## Scope

Abuse resistance and its security rationale.

## What an attacker gains without limits

| Endpoint class | Abuse | Impact |
| --- | --- | --- |
| Auth-adjacent | credential probing, token spraying | account takeover |
| Telemetry ingest | evidence poisoning, storage exhaustion | bad decisions, cost |
| Releases | request floods, provider quota burn | provider lockout |
| Webhooks | CPU exhaustion via HMAC + parse | availability |
| Approval | brute force of approval ids | unauthorised approval |
| Export | bulk data exfiltration | privacy |

## Limits as security boundaries

| Class | Limit | Key |
| --- | --- | --- |
| Global per IP | 300/min | IP |
| Per user | 300/min | user id |
| Auth failures | 20/min, then 15 min block | IP + user |
| Telemetry | 600/min, 20 000/min burst | API key |
| Webhooks | 1 000/min | installation |
| Approval decisions | 20/min | user |
| Export | 5/hour | organisation |

Limits are enforced **before** expensive work (JWT verification is cheap; DB work is not). The limiter is the first middleware after request id.

## Distributed enforcement

Counters live in Upstash Redis with a fixed-window + token bucket hybrid: a coarse fixed window for cheap checks and a token bucket for burst smoothing. On Redis failure the limiter falls back to per-instance in-memory counters at 2× the limit — chosen so an outage does not lock users out, while still bounding abuse. The fallback is logged and alerted because it weakens the control.

## Response shape

`429` with `Retry-After`, `RateLimit-Limit`, `RateLimit-Remaining`, `RateLimit-Reset`, and code `rate_limit.exceeded`. No indication of whether the target resource exists.

## Security-specific rules

- Auth-failure blocks are keyed to IP **and** user to avoid punishing a shared NAT while still stopping a single account attack.
- Limits cannot be bypassed by changing `X-Organization-Id` (keyed on user/key, not org).
- Admin roles get higher limits but not unlimited ones.

## Testing

- Burst of 1 000 requests → 429 after the documented count.
- Distributed test with 2 instances sharing Redis.
- Redis down → fallback active, 2× limit, alert fired.
- Limit does not leak resource existence.

## Acceptance criteria

- Every expensive class has a limit.
- Fallback behaviour defined and tested.
- 429 includes retry metadata.

## Related documents

- [api-security](api-security.md)
- [threat-model](threat-model.md)
