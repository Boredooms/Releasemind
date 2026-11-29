# Integration Implementation Plan

## Purpose

Sequence provider work so no unverified shape reaches production code.

## Scope

Flagsmith, GitHub, Clerk, Resend, Better Stack.

## Order

| Step | Work | Proof |
| --- | --- | --- |
| 1 | `provider` trait + domain types | compile-time isolation |
| 2 | Flagsmith mock server | fault modes exercised |
| 3 | Flagsmith adapter (read) | fixture parse tests |
| 4 | Adapter (write: segment percentage) | mock asserts write |
| 5 | Verification (re-read + edge probe) | mismatch detected |
| 6 | Drift classification | four classes tested |
| 7 | GitHub App JWT + installation token | expiry tests |
| 8 | Webhook verify + dedupe + enrichment | tamper tests |
| 9 | Resend client + templates + capture in tests | email snapshot |
| 10 | Clerk verification (server side) | token edge cases |
| 11 | Better Stack heartbeats + OTLP | drill |
| 12 | Live verification pass (staging) | recorded in flagsmith-verification |

## Rules

- Provider paths appear in exactly one module per provider.
- Every write is followed by a verification read.
- Unknown fields ignored; missing expected fields are errors, not defaults.
- Mark unverified shapes with `UNVERIFIED` comments and a docs link.
- No provider call inside a database transaction.

## Live verification record

Step 12 produces: date, operator, endpoint, request/response summary (no secrets), and a diff against the adapter's expectations. Until it exists, the integration is "implemented against documentation", not "verified".

## Traps

| Trap | Consequence |
| --- | --- |
| Trusting a 200 as success | false "applied" |
| Retrying 401s | locked credentials, alert storms |
| Caching provider state as truth | missed drift |
| Parsing with permissive defaults | silent wrong behaviour |

## Acceptance criteria

- Steps 1–12 complete for MVP.
- Live verification recorded before production.
- One module per provider.

## Related documents

- [flagsmith-verification](../07-integrations/flagsmith-verification.md)
- [integration-retry-strategy](../07-integrations/integration-retry-strategy.md)
