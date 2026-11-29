# Control Plane Service

## Purpose

Specify the public API service: routes, responsibilities, transaction boundaries, caching, and its explicit non-responsibilities.

## Scope

`services/control-plane`. Route payloads in [05-api](../05-api/api-overview.md). Schema in [06-database](../06-database/database-overview.md).

## Responsibility

The only service the browser calls for management. It authenticates, authorises, validates, persists intent, and emits events. It never performs provider writes, never aggregates telemetry, never sends email directly.

## Router composition

```text
/api/v1
  /me
  /organizations           GET POST
  /organizations/{id}      GET PATCH DELETE
  /organizations/{id}/members  GET POST PATCH DELETE
  /organizations/{id}/invitations
  /projects                GET POST
  /projects/{id}           GET PATCH DELETE
  /projects/{id}/flags     GET
  /projects/{id}/segments  GET
  /projects/{id}/api-keys  GET POST DELETE
  /releases                GET POST
  /releases/{id}           GET
  /releases/{id}/analyze   POST
  /releases/{id}/start     POST
  /releases/{id}/advance   POST
  /releases/{id}/pause     POST
  /releases/{id}/resume    POST
  /releases/{id}/rollback  POST
  /releases/{id}/approve   POST
  /releases/{id}/reject    POST
  /releases/{id}/verify-flags POST
  /releases/{id}/timeline  GET
  /releases/{id}/telemetry GET (proxy to telemetry-engine read model)
  /releases/{id}/health    GET (proxy)
  /approvals               GET
  /approvals/{id}/approve  POST
  /approvals/{id}/reject   POST
  /audit-logs              GET
  /integrations            GET POST DELETE
  /integrations/flagsmith  GET POST
/health/live /health/ready
```

## Middleware stack (outer → inner)

1. `TraceLayer` (OTel span, request id)
2. `TimeoutLayer` 15 s
3. `RequestBodyLimitLayer` 1 MiB
4. CORS (exact origins, credentials false — JWT in header)
5. Request id + organisation context extraction
6. Auth (JWT) except health
7. Permission extractor per route
8. Handler

## Transaction boundaries

| Operation | Transaction contents |
| --- | --- |
| Create release | insert release, stages, flags, policy; audit; outbox |
| Command (start/advance/pause/…) | status guard update (`WHERE status=$expected`), audit, outbox |
| Approve/reject | approval row `FOR UPDATE`, status, stage status, audit, outbox |
| Invite member | invitation row, audit, outbox |
| Connect integration | encrypted credential, validation status, audit |

Nothing else is done in these transactions: provider calls, emails and analysis are asynchronous.

## Caching

| Data | Where | TTL | Invalidation |
| --- | --- | --- | --- |
| JWKS | process | 12 h | unknown `kid` |
| Membership+role | process | 30 s | `membership.changed` event |
| Flags list per project | Redis | 300 s | on connect/verify, manual refresh |
| Timeline first page | Redis | 10 s | on new audit event for release |

Cache misses must never cause a write.

## Read model proxying

`/releases/{id}/telemetry` and `/releases/{id}/health` call telemetry-engine internally (HMAC signed, 5 s timeout). On failure, return `503 telemetry.unavailable` with cached last window if present.

## Idempotency

All POST/PATCH/DELETE accept `Idempotency-Key`. Key stored with request hash; a repeat with a different body returns `409 idempotency.key_reuse`. Details in [idempotency](idempotency.md).

## Startup sequence

1. Parse + validate config (fail fast on missing secret).
2. Init tracing/OTel.
3. Connect pool; assert schema version ≥ expected (`_sqlx_migrations` max).
4. Warm JWKS (non-fatal).
5. Bind `0.0.0.0:$PORT`, register graceful shutdown.

## Shutdown sequence

1. Stop accepting new connections.
2. Drain in-flight ≤ 25 s.
3. Flush OTel spans (5 s budget).
4. Close pool.

## Failure surfaces

| Condition | Response |
| --- | --- |
| DB unreachable | `503 service.unavailable`, readiness false |
| Redis unreachable | continue degraded (no cache, DB-backed idempotency) |
| Telemetry-service unreachable | proxy routes `503`, others unaffected |
| Invalid state transition | `409 release.invalid_transition` |

## Dependencies

[auth-flow](../02-architecture/authentication-flow.md), [persistence crate](crate-architecture.md).

## Acceptance criteria

- No handler performs a provider HTTP call (asserted by a lint test scanning for `reqwest` usage in the crate).
- Every write route has an idempotency test.
- p95 read latency ≤ 200 ms at 50 rps.

## Related documents

- [api-design-standards](api-design-standards.md)
- [service-boundaries](../02-architecture/service-boundaries.md)
