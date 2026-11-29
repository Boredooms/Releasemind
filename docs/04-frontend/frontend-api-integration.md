# Frontend API Integration

## Purpose

Specify the API client: base URL, auth injection, typing, error normalisation, idempotency and upload-free constraints.

## Scope

Browser → Control Plane. Endpoint contracts in [05-api](../05-api/api-overview.md).

## Configuration

| Variable | Purpose |
| --- | --- |
| `VITE_API_BASE_URL` | e.g. `https://api.releasemind.app` (local `http://127.0.0.1:8080`) |
| `VITE_CLERK_PUBLISHABLE_KEY` | Clerk frontend key |
| `VITE_APP_ENV` | `local` \| `staging` \| `production` (drives env chip) |

No secrets. The Flagsmith management token and all provider credentials exist only server-side.

## Client shape

```ts
// lib/api/client.ts
type RequestOptions = { method: 'GET'|'POST'|'PATCH'|'DELETE'; body?: unknown;
  idempotencyKey?: string; signal?: AbortSignal; query?: Record<string, string|number|undefined> };

async function request<T>(path: string, opts: RequestOptions): Promise<T>;
```

Behaviour:

1. Attaches `Authorization: Bearer <clerk token>` (fresh via `getToken()`).
2. Attaches `X-Organization-Id` from the store.
3. Generates `Idempotency-Key` (UUIDv7) for POST/PATCH/DELETE unless provided.
4. Serialises JSON, sets `Content-Type`.
5. Parses error envelope into `ApiError`.
6. Adds `X-Request-Id` from crypto.randomUUID for support correlation.

## Typing

- `types/api.d.ts` generated from the OpenAPI document (`openapi-typescript`).
- Hand-written wrappers per resource with narrowed return types, e.g. `getRelease(id): Promise<Release>`.
- Zod schemas for request bodies derived from the same rules as the server (shared constraints documented in [validation-strategy](../03-backend/validation-strategy.md)).
- Compile-time check: a CI job regenerates types and fails on diff.

## Error normalisation

```ts
class ApiError extends Error {
  code: string; status: number; details?: { field?: string; issue: string }[];
  requestId?: string; retryable: boolean;
}
```

Rules: no component handles raw `fetch`; every error is an `ApiError`; `isApiError(e)` type guard used in catch blocks.

## Commands and polling

| Command | Client behaviour |
| --- | --- |
| `POST /releases/{id}/advance` | expects 202; then poll `GET /releases/{id}` every 3 s (max 60 s) until status changes or `applying` resolves |
| `POST /releases/{id}/verify-flags` | 202; poll release detail |
| `POST /approvals/{id}/approve` | 200; invalidate approval and release |
| telemetry ingest (customer) | not via browser |

Polling stops on: success, failure, tab hidden, or 60 s elapsed (then shows "Still applying — check again").

## Timeouts and cancellation

- `AbortController` per query; cancelled on unmount and org switch.
- Client timeout 20 s; server may take up to 15 s.
- Retries: GET 2 with backoff; mutations none.

## Auth expiry

On `401 auth.token_expired`: call `getToken({ skipCache: true })` once, retry the request; second failure → redirect to `/login?reason=session_expired` preserving the current path.

## Rate limits

On `429`: read `Retry-After`, disable the triggering control with a countdown, show inline message. Never auto-loop.

## Files and exports

- Audit CSV export: `GET /audit-logs/export` returns a signed URL (5 min) — the browser downloads directly.
- No file uploads in v1 except a future logo; not implemented.

## Security constraints

- Never render provider tokens; integration responses return masked metadata only.
- No token in URL query strings.
- `localStorage` holds preferences only, never tokens (Clerk manages session).
- All API hosts must be HTTPS in non-local builds.

## Dependencies

[navigation-and-routing](navigation-and-routing.md).

## Acceptance criteria

- Generated types match the OpenAPI document in CI.
- Every mutation sends an idempotency key (test).
- 401 refresh path tested.

## Related documents

- [frontend-state-management](frontend-state-management.md)
- [openapi-strategy](../05-api/openapi-strategy.md)
