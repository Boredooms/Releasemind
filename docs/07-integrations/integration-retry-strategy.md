# Integration Retry Strategy

## Purpose

Give per-provider retry, timeout and idempotency rules that compose with the global policy.

## Scope

Provider calls. Global rules in [retry-strategy](../03-backend/retry-strategy.md).

## Matrix

| Provider | Connect | Request | Attempts | Retry on | Never retry | Idempotency basis |
| --- | --- | --- | --- | --- | --- | --- |
| Flagsmith read | 3 s | 10 s | 3 | 5xx, 429, timeout | 401, 403, 404, 400 | GET |
| Flagsmith write | 3 s | 10 s | 3 | 429, 5xx after reconcile | 401, 404, timeout (reconcile first) | pre-read + operation key |
| GitHub read | 3 s | 10 s | 3 | 5xx, 403 secondary limit | 401, 404 | GET |
| GitHub token | 3 s | 10 s | 2 | 5xx | 401 (bad key), 403 | single-flight |
| Resend send | 3 s | 10 s | 3 | 429, 5xx | 422, 401 | `notification_attempts` unique |
| Clerk JWKS | 3 s | 5 s | 2 | 5xx, timeout | 4xx | GET, cached |
| OTLP export | 3 s | 10 s | 3 | 5xx, timeout | 4xx | at-least-once, bounded buffer |

## Flagsmith-specific rule

The only genuinely risky operation is the segment update. Its retry protocol:

```text
attempt 1: write
  ok        → verify
  timeout   → reconcile (read); if desired reached → verify; else attempt 2
  5xx       → backoff → attempt 2
  429       → wait Retry-After → attempt 2
  401/404   → fail permanently
attempts exhausted → mark failed, pause release, incident candidate
```

Never re-issue a blind write after a timeout.

## GitHub enrichment

PR file listing and commit comparison are reads; retry freely with backoff. On persistent failure (5×), the change is retained with `changed_paths = null` and `analysis_degraded = true`; risk scoring falls back to file counts from the webhook payload.

## Rate-limit handling

| Provider | Signal | Behaviour |
| --- | --- | --- |
| Flagsmith | 429 | honour `Retry-After` (default 5 s if absent) |
| GitHub | 403 with `X-RateLimit-Remaining: 0` | wait until `X-RateLimit-Reset` |
| GitHub | 403 secondary rate limit | 60 s minimum wait, then backoff |
| Resend | 429 | honour header |

When a breaker opens for a provider, queued work is requeued with `available_at = now + 30s`, not dropped.

## Dead-letter policy

Provider failures that exhaust retries produce:

1. `release_operations.status = 'failed'` with `error_code`,
2. release/stage paused (for writes),
3. outbox event retained for inspection,
4. alert if it was a write.

Read failures never pause a release; they degrade the UI with explicit staleness.

## Circuit breaker thresholds

| Provider | Open after | Cooldown |
| --- | --- | --- |
| Flagsmith | 5 failures / 30 s | 30 s |
| GitHub | 5 failures / 30 s | 60 s |
| Resend | 3 failures / 5 min | 5 min |
| Clerk JWKS | 3 failures / 60 s | 30 s (cached keys still served) |

## Observability

`provider_attempts_total{provider,attempt}`, `provider_failures_total{provider,reason}`, `breaker_state{provider}`.

## Testing

| Test | Expectation |
| --- | --- |
| Flagsmith timeout then GET shows desired | applied via reconcile, single write |
| Flagsmith 429 twice then 200 | succeeds within attempts |
| Flagsmith 401 | fails immediately, no retry |
| GitHub 403 reset in 2 s | waits and succeeds |
| Resend duplicate event | one send |

## Dependencies

[integrations-overview](integrations-overview.md), [retry-strategy](../03-backend/retry-strategy.md).

## Acceptance criteria

- Per-provider rules implemented as configuration, not scattered conditionals.
- No write retried without reconcile.
- Breaker state visible in metrics.

## Related documents

- [failure-handling](../02-architecture/failure-handling.md)
