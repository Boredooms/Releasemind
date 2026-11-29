# Failure Handling

## Purpose

Enumerate failure modes, their detection, user-visible effect, automated response and recovery, so incidents follow a known path.

## Scope

Platform-internal failures. Provider behaviour: [integrations-overview](../07-integrations/integrations-overview.md). Runbooks: [failure-runbooks](../14-operations/failure-runbooks.md).

## Failure matrix

| ID | Failure | Detection | User effect | Automatic response | Recovery |
| --- | --- | --- | --- | --- | --- |
| F-01 | PostgreSQL unavailable | readiness probe, query error | 503 on writes/reads | retry with backoff, circuit breaker | provider restore; retry queued commands |
| F-02 | Redis unavailable | ping failure | rate limiting loosened, no distributed lock | fall back to DB advisory locks + in-process buckets | reconnect |
| F-03 | Clerk JWKS unreachable | fetch error | new sessions fail; cached sessions OK ≤ 5 min | stale cache | retry |
| F-04 | Flagsmith 5xx | HTTP status | stage stuck in `applying` | 3 retries with jitter | after retries: `failed`, pause |
| F-05 | Flagsmith timeout | client timeout (10 s) | ambiguous | **reconcile first** (GET), not blind retry | if observed == desired → applied |
| F-06 | Read-back mismatch | comparator | stage not advanced | retry apply ≤ 3 | `verification_failed`, pause, incident |
| F-07 | GitHub webhook flood | rate limiter | 429 to GitHub | drop with 429 (GitHub retries) | automatic |
| F-08 | Duplicate webhook | delivery id unique | none | 200 duplicate | — |
| F-09 | Worker crash mid-operation | lease expiry | delayed | recover, reconcile provider, continue | automatic |
| F-10 | Outbox backlog | lag metric | delayed transitions | scale consumer / alert | ops |
| F-11 | Dead letter | counter | transition lost from flow | alert, manual replay | runbook |
| F-12 | Telemetry gap | window count 0 | decision `UNKNOWN` | none (by design) | operator extends window |
| F-13 | Malformed telemetry | schema validation | event rejected | count rejected, 202 with counts | client fix |
| F-14 | Email failure | Resend error | no email | retry 3, in-app record remains | manual resend |
| F-15 | Migration mismatch at boot | startup check | service refuses to start | fail fast | deploy correct version |
| F-16 | Clock skew | JWT/HMAC checks | auth failures | reject | fix NTP |

## Degraded modes

```mermaid
flowchart TD
  N[Normal] -->|Redis down| D1[Degraded: local rate limits, DB locks]
  N -->|Clerk JWKS stale| D2[Degraded: cached sessions only]
  N -->|Flagsmith down| D3[Hold: no writes, read cached observed]
  D1 --> N
  D2 --> N
  D3 --> N
```

| Mode | Still works | Blocked |
| --- | --- | --- |
| Redis down | all release history, approvals, provider writes | cross-instance rate limits, shared locks |
| Clerk stale | existing sessions, background work | new sign-ins |
| Flagsmith down | reads, approvals, audit, telemetry | stage application and verification |

## Never-do rules

1. Never mark `applied` on timeout without reconciliation.
2. Never retry a non-idempotent provider write without checking observed state.
3. Never convert `UNKNOWN` into `PASS` to unblock a pipeline.
4. Never auto-rollback on a single failed window without policy (`auto_rollback = false` by default).
5. Never swallow an error into a 200 response.

## Detection thresholds

| Signal | Warning | Page |
| --- | --- | --- |
| 5xx rate | > 1 % / 5 min | > 5 % / 5 min |
| p95 latency | > 1 s | > 3 s |
| Outbox lag | > 60 s | > 300 s |
| Verification failures | 1 in 30 min | 3 in 30 min |
| Ready probe failures | 1 | 2 consecutive |

## Dependencies

[resilience-strategy](resilience-strategy.md).

## Acceptance criteria

- Each row has an executable test in [chaos-testing](../11-testing/chaos-testing.md) or a documented manual drill.
- Degraded modes are asserted by integration tests with Redis/Clerk/Flagsmith disabled.

## Related documents

- [circuit-breakers](../03-backend/circuit-breakers.md)
- [retry-strategy](../03-backend/retry-strategy.md)
- [alerting](../09-observability/alerting.md)
