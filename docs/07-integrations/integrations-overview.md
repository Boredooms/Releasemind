# Integrations Overview

## Purpose

Define how ReleaseMind integrates with each external provider, the verification policy for provider claims, and the shared adapter contract.

## Scope

All providers. Individual documents follow.

## Provider inventory

| Provider | Role | Boundary owner | Document |
| --- | --- | --- | --- |
| Flagsmith | feature management and targeting | `releasemind-integrations::flagsmith` | [flagsmith-integration](flagsmith-integration.md) |
| GitHub | source control and CI events | `::github` | [github-app-integration](github-app-integration.md) |
| Clerk | identity | `crates/auth` | [clerk-integration](clerk-integration.md) |
| Supabase | managed PostgreSQL | infrastructure only | [supabase-postgresql](supabase-postgresql.md) |
| Upstash | Redis | `releasemind-cache` | [upstash-redis](upstash-redis.md) |
| Resend | email | `::email` | [resend-integration](resend-integration.md) |
| OpenTelemetry | traces/metrics export | `crates/observability` | [opentelemetry-integration](opentelemetry-integration.md) |
| Better Stack | uptime, log/alert sink | ops configuration | [better-stack-integration](better-stack-integration.md) |
| Sentry (roadmap) | error tracking | not implemented | [sentry-integration-roadmap](sentry-integration-roadmap.md) |

## Verification policy

**Non-negotiable:** no provider endpoint, scope, limit or price is asserted in this documentation unless it is either

1. taken from the provider's official documentation (with a link), or
2. marked `UNVERIFIED` with what must be checked manually.

Every provider document carries:

- `Verified: 2026-11-28` (documentation review date, not a runtime check)
- `Status of limits/pricing: UNVERIFIED` where applicable.

Free-tier and pricing information changes frequently and is **not** relied upon architecturally. The product must function on a paid plan; free tiers are a convenience for the demo environment.

## Shared adapter contract

Every adapter implements:

```rust
pub trait ProviderAdapter {
    fn name(&self) -> &'static str;
    async fn validate(&self) -> Result<ProviderHealth, ProviderError>;
    async fn call(&self, req: ProviderRequest) -> Result<ProviderResponse, ProviderError>;
}
```

Common behaviours:

| Concern | Rule |
| --- | --- |
| Timeouts | connect 3 s, request 10 s |
| Retries | ≤ 3, exponential with jitter, only for idempotent or reconcile-safe calls |
| Auth | credential decrypted per call; never cached in plaintext beyond the request |
| Trace | span per call with provider, operation, status code (never body) |
| Errors | normalised to `ProviderError` variants: `Unauthorized`, `NotFound`, `RateLimited`, `Timeout`, `Unavailable`, `InvalidResponse`, `Unknown` |
| Body capture | truncated 500 chars, redacted keys (`token`, `key`, `authorization`, `secret`) |
| Contract tests | recorded fixtures + live smoke test in staging |

## Credential handling

| Provider | Credential | Storage |
| --- | --- | --- |
| Flagsmith | organisation API token | encrypted column per integration |
| GitHub | App private key + webhook secret | environment variables |
| Clerk | JWKS URL + issuer (public), secret key (server-only, optional for our flows) | environment |
| Supabase | database credentials | environment |
| Upstash | Redis URL with password | environment |
| Resend | API key | environment |
| OTLP | endpoint + headers | environment |

No credential is ever returned by an API, logged, or included in an error message. See [integration-secret-management](integration-secret-management.md).

## Failure isolation

| Provider down | Effect | Mitigation |
| --- | --- | --- |
| Flagsmith | no writes, no verification; releases hold | pause application, cached reads with explicit staleness |
| GitHub | no new change context; webhooks queue at GitHub | releases still operable with manual changes |
| Clerk | no new sessions | existing sessions valid until expiry |
| Supabase | platform down | no mitigation beyond restore |
| Upstash | degraded mode | DB locks, local limits |
| Resend | no email | in-app notification badge remains |
| OTLP/Better Stack | no export | local logs remain; buffers limited |

## Testing expectations

- Unit: adapter mapping with recorded fixtures.
- Contract: schema validation of provider responses; fails loudly when a field disappears.
- Integration: staging smoke test per provider, run daily.
- Never mock the real Flagsmith write in the demo path (see [mvp-acceptance-plan](../15-implementation/mvp-acceptance-plan.md)).

## Dependencies

[source-of-truth-policy](../00-governance/source-of-truth-policy.md).

## Acceptance criteria

- Every provider document states what is verified vs unverified.
- Every adapter has normalised error handling and a timeout.
- No credential appears in any response or log (tested).

## Related documents

- [integration-secret-management](integration-secret-management.md)
- [integration-retry-strategy](integration-retry-strategy.md)
