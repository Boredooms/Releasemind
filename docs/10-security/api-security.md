# API Security

## Purpose

Define API-level protections: input handling, headers, CORS, error hygiene and abuse resistance.

## Scope

Public and internal APIs.

## Controls

| Area | Control |
| --- | --- |
| Authentication | JWT / API key per surface ([api-authentication](../05-api/api-authentication.md)) |
| Authorisation | Permission extractor + tenant scope |
| Input | Size limits (1 MiB JSON, 5 MiB webhooks), unknown fields rejected, strict types |
| Injection | Bound parameters only; allowlisted sort/filter fields |
| CORS | Exact origins, no credentials, explicit headers |
| Headers | `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `Referrer-Policy: no-referrer`, HSTS in prod |
| Errors | Stable codes, no internals, request id always |
| Rate limits | Per user/key/IP ([rate-limiting](../05-api/rate-limiting.md)) |
| Idempotency | Required on commands |
| Enumeration | 404 for foreign/nonexistent, uniform timing where practical |
| Pagination | Cursor, bounded limit |
| Logging | No bodies, no tokens |

## CORS configuration

```text
allowed origins: https://releasemind.app, https://staging.releasemind.app, http://127.0.0.1:5173
allowed methods: GET, POST, PATCH, DELETE, OPTIONS
allowed headers: Authorization, Content-Type, Idempotency-Key, X-Organization-Id, X-Request-Id
credentials: false
max-age: 600
```

Wildcard origins are forbidden.

## Error hygiene

| Rule | Reason |
| --- | --- |
| No stack traces | information disclosure |
| No provider bodies | may contain secrets or internal ids |
| No distinguishing "exists but forbidden" | enumeration |
| Consistent shape | prevents parser confusion |

## Abuse cases

| Case | Mitigation |
| --- | --- |
| Mass release creation | 20 commands/min, audit, alert on burst |
| Approval spam | approvals bound to stage; dedupe index |
| Webhook flood | per-installation limit, 429 |
| Telemetry poisoning | key scope, attribution rules, anomaly counters |
| Scraping lists | pagination limits, rate limits |

## Security headers verification

A test asserts headers on a production-config router; the Vercel config sets them for static assets.

## Testing

- CORS preflight from unlisted origin rejected.
- 1 MiB body rejected with 413.
- Unknown JSON field → 422.
- Injection payload in a filter → 422 or empty set, never 500.
- Error body contains no `SELECT`, `panic`, or file path.

## Acceptance criteria

- All controls implemented and tested.
- Headers present on every response.
- No wildcard CORS in any environment.

## Related documents

- [webhook-security](webhook-security.md)
- [api-errors](../05-api/api-errors.md)
