# Frontend Error Handling

## Purpose

Define how errors are caught, presented, logged and recovered from in the client.

## Scope

Client-side error surfaces. Server codes in [api-errors](../05-api/api-errors.md).

## Layers

| Layer | Handles | Presentation |
| --- | --- | --- |
| Router `errorComponent` | render/route errors | full-page panel with retry + back |
| Query boundary | fetch errors | inline panel in the affected region |
| Mutation handler | command errors | toast + inline field/panel |
| Global boundary | unexpected render crash | "Something broke" + request id + reload |
| Clerk provider | auth failures | redirect or banner |

## Mapping table

| Condition | UI |
| --- | --- |
| `401 auth.*` | refresh token once; else redirect `/login` |
| `403 authz.forbidden` | inline panel "Requires *permission*" + role hint |
| `404 resource.not_found` | resource panel "Release not found" + back to list |
| `409 release.invalid_transition` | panel with current status + "Reload" |
| `409 approval.expired` | banner + "Request new approval" |
| `409 verification.mismatch` | danger panel with diff (desired vs observed) + "Reconcile" |
| `409 idempotency.*` | info toast "Already submitted"; show last response if available |
| `422 validation.failed` | field errors + summary; focus first |
| `429` | inline countdown; controls disabled until reset |
| `502/503 integration.*` | warning banner with retry and last successful call time |
| `503 db.unavailable` | global banner "Service degraded"; retry |
| `500` | error panel with code + request id + copy |
| Network failure | "Cannot reach ReleaseMind" + retry + status link |

## Copy rules

- Lead with what happened, then what to do.
- Always include the machine code for support (`mono`, 11 px).
- Never blame the user ("Invalid input" is fine, "You made an error" is not).
- Never show raw provider JSON; summarise ("Flagsmith rejected the update: segment not found").

## Retry behaviour

| Surface | Retry |
| --- | --- |
| Query | automatic 2× for 5xx/429 |
| Mutation | manual only |
| Verification | explicit "Retry verification" allowed 3× |
| Telemetry fetch | automatic on refocus |

## Logging

Client errors are sent to the backend log sink (roadmap: Sentry) with: `request_id`, `route`, `code`, `status`, never the request body for mutations containing thresholds or names. Consent-free operational logging only (no user identifiers beyond internal id hash).

## Offline/degraded

- Detect `navigator.onLine === false` → banner "You are offline. Changes cannot be saved."
- Restore → dismiss banner, refetch active queries.
- Do not queue mutations; risk of stale approvals is unacceptable.

## Testing

| Case | Test |
| --- | --- |
| 401 refresh | MSW returns 401 then 200 |
| 403 panel | role-limited render |
| 422 field errors | form submission snapshot |
| 500 panel | error boundary test |
| Offline banner | Playwright offline mode |

## Dependencies

[frontend-api-integration](frontend-api-integration.md).

## Acceptance criteria

- Every code in the mapping table has a fixture.
- No error renders a stack trace or provider payload.
- Request id is always visible on 5xx.

## Related documents

- [interaction-design](interaction-design.md)
- [screens/settings](screens/settings.md) (error pages)
