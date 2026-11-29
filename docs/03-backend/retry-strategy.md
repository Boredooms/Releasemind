# Retry Strategy and Circuit Breakers

## Purpose

Define exactly when and how to retry, when not to, and how to stop calling a failing dependency.

## Scope

HTTP client behaviour, retries in consumers and circuit breaker thresholds.

## Retry policy

```text
attempts: 3 (initial + 2 retries) default, max 3 total for provider writes
base: 250 ms
factor: 2
cap: 5 s
jitter: full (uniform 0..delay)
deadline: 45 s per command
```

Retry allowed only when:

1. The operation is idempotent or the error proves no effect occurred (connection refused, 429 before processing, 503 with no body).
2. The total deadline is not exceeded.
3. The circuit breaker is closed or half-open.

Never retry:

| Case | Reason |
| --- | --- |
| 401/403 | credentials invalid; retrying harms |
| 404 on a mapped resource | configuration wrong |
| 422/400 | request invalid |
| Timeout on a write | must reconcile first |
| Non-idempotent POST | duplicate risk |
| Domain rejections | not transient |

## Timeout-reconcile pattern

```mermaid
sequenceDiagram
  participant O as Orchestrator
  participant P as Provider
  O->>P: PATCH segment
  P--xO: no response (timeout)
  O->>P: GET segment (reconcile)
  alt observed == desired
    O->>O: record applied (source=reconciled)
  else observed != desired
    O->>P: PATCH again (retry 1 of 3)
  end
```

This is the single most important rule in the system: a timeout is **not** a failure, it is an unknown outcome.

## Circuit breaker

| Parameter | Value |
| --- | --- |
| Failure threshold | 5 failures within 30 s |
| Open duration | 30 s |
| Half-open trials | 1 |
| Successes to close | 2 consecutive |
| Counted failures | 5xx, timeout, connection error |
| Not counted | 4xx except 429 |
| Scope | per provider host per process |

States:

```mermaid
stateDiagram-v2
    [*] --> Closed
    Closed --> Open: 5 failures / 30s
    Open --> HalfOpen: after 30s
    HalfOpen --> Closed: 2 successes
    HalfOpen --> Open: any failure
```

When open:

- orchestrator requeues the event with `available_at = now() + 30s`
- the operation is not marked failed
- alert fires if open > 2 min

## Rate-limit handling

| Provider response | Behaviour |
| --- | --- |
| 429 with `Retry-After: N` | requeue at `now() + N + jitter` |
| 429 without header | exponential backoff from 5 s |
| Repeated 429 (> 10/min) | open breaker for 60 s, alert |

## Consumer retries

Outbox events: attempts up to 10 with exponential backoff; then dead letter. Configurable but bounded.

Jobs: attempts up to 5; no retry for `validation` class errors (permanent).

## Idempotency requirement

No retry path may exist without an idempotency guarantee. If a handler is not idempotent, it must be made idempotent before retries are enabled — this is a review condition.

## Observability

| Metric | Meaning |
| --- | --- |
| `http_client_attempts_total{provider,outcome}` | attempt counts |
| `http_client_retries_total{provider,reason}` | retry reasons |
| `circuit_state{provider}` | 0 closed, 1 half, 2 open |
| `provider_timeout_total{provider}` | timeouts |

## Dependencies

[resilience-strategy](../02-architecture/resilience-strategy.md).

## Acceptance criteria

- Unit tests assert no retry on 401/404/422.
- Timeout test asserts reconcile before retry.
- Breaker opens after 5 failures and closes after 2 successes.

## Related documents

- [failure-handling](../02-architecture/failure-handling.md)
- [integration-retry-strategy](../07-integrations/integration-retry-strategy.md)
