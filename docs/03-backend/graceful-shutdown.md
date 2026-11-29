# Graceful Shutdown

## Purpose

Ensure deploys and restarts never lose in-flight work, never leave a provider operation unverified, and never accept traffic while stopping.

## Scope

Signal handling and drain sequences for all five services.

## Trigger

`SIGTERM` (Render) or `SIGINT` (local). `SIGKILL` (after the platform grace period) cannot be handled; the design must tolerate it via leases and outbox.

## Web services sequence

```text
1. Mark not-ready  (/health/ready -> 503 immediately)
2. Stop accepting new connections (axum graceful shutdown)
3. Drain in-flight requests, max 25 s
4. Stop background loops (window closer, pollers)
5. Flush OTel spans (<= 5 s)
6. Close DB pool, Redis connection
7. Exit 0
```

Total budget: 30 s, inside Render's default 30 s stop window.

## Worker sequence

```text
1. Stop claiming new outbox rows / jobs
2. Finish the current item (bounded by the 45 s command deadline)
3. Release held advisory locks by committing or rolling back
4. Flush OTel
5. Close pool, exit 0
```

If the current provider call cannot finish within 10 s after SIGTERM, the operation row stays `in_flight`; the lease expires and recovery reconciles. That is safe by design.

## Readiness semantics

Readiness flips to false **before** draining so the platform stops routing new traffic and uptime monitors do not record a false failure window longer than necessary.

## Idempotency guarantee across restarts

| Interrupted state | Outcome |
| --- | --- |
| Request received, transaction not committed | client retries with same `Idempotency-Key` |
| Transaction committed, response lost | same key replays stored response |
| Outbox claimed, not dispatched | lease expires, reprocessed |
| Provider write done, verification not persisted | reconcile on retry; no duplicate write |
| Job claimed, not completed | reclaim after lease |

## Testing

- Send SIGTERM during a slow request: request completes, new one refused.
- Send SIGTERM during a provider call: operation ends `in_flight`, recovery converges.
- Assert no `panic` in logs, exit code 0.

## Dependencies

[health-checks](health-checks.md), [resilience-strategy](../02-architecture/resilience-strategy.md).

## Acceptance criteria

- All services exit 0 on SIGTERM in tests.
- Readiness is false within 100 ms of signal.
- No duplicate provider write after restart (chaos test).

## Related documents

- [render-backend-deployment](../12-deployment/render-backend-deployment.md)
- [chaos-testing](../11-testing/chaos-testing.md)
