# Circuit Breakers

## Purpose

Define how ReleaseMind stops calling a failing dependency, so outages degrade predictably instead of amplifying.

## Scope

Outbound calls: Flagsmith, GitHub, Resend, Clerk JWKS, Redis, database.

## State machine

```mermaid
stateDiagram-v2
  [*] --> Closed
  Closed --> Open: failure_threshold reached
  Open --> HalfOpen: cooldown elapsed
  HalfOpen --> Closed: probe succeeds
  HalfOpen --> Open: probe fails
```

## Parameters

| Dependency | Threshold | Cooldown | Probe | Scope |
| --- | --- | --- | --- | --- |
| Flagsmith (per integration) | 5 failures / 60 s | 60 s | 1 request | integration id |
| GitHub (per installation) | 5 / 60 s | 30 s | 1 | installation |
| Resend | 3 / 60 s | 120 s | 1 | global |
| Clerk JWKS | 3 / 60 s | 30 s | 1 | global |
| Redis | 3 / 10 s | 10 s | 1 | global |

Redis's breaker is deliberately short: rate limiting should recover quickly, and the fallback is safe.

## What counts as a failure

| Class | Counts |
| --- | --- |
| Timeout, connection error | yes |
| 5xx from provider | yes |
| 429 | no (respected via `Retry-After`, not a breaker failure) |
| 401/403 | no — permanent; disables the integration and notifies instead |
| 404 on a known resource | no — configuration error |

## Behaviour while open

| Dependency | Effect |
| --- | --- |
| Flagsmith | verification cannot run → release `paused`, decision `unknown` |
| GitHub | enrichment degraded, banner in release detail |
| Resend | notification queued, one retry, then marked undelivered |
| Clerk JWKS | cached keys used up to 12 h, then 503 |
| Redis | limiter fallback at 2× limits |

Never: continue as if the call succeeded.

## Interaction with retries

Retries occur inside the closed state with backoff. When the breaker opens, retries stop immediately: the combined effect prevents retry storms.

## Observability

Metric `provider_calls_total{result="circuit_open"}` and a log at `warn` on each transition. Dashboard panel shows state per dependency.

## Testing

- Threshold reached → open, no further calls for cooldown.
- Half-open probe success → closed; failure → open with doubled cooldown (capped 10×).
- 401 does not open the breaker but disables the integration.
- Flagsmith open causes `paused` + `unknown`, never `pass`.

## Dependencies

[retry-strategy](retry-strategy.md).

## Acceptance criteria

- Every outbound dependency has a breaker.
- Open state always leads to a truthful `unknown`/degraded surface.
- Transitions observable.

## Related documents

- [resilience-strategy](../02-architecture/resilience-strategy.md)
- [failure-handling](../02-architecture/failure-handling.md)
