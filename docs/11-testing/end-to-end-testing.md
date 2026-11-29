# End-to-End Testing

## Purpose

Verify complete user journeys across frontend, backend and the provider mock.

## Scope

Playwright against a full local stack.

## Stack under test

| Component | Instance |
| --- | --- |
| Frontend | Vite preview at `http://127.0.0.1:4173` |
| API | control-plane at `http://127.0.0.1:8080` |
| DB | dedicated test database, migrated + seeded |
| Providers | Flagsmith mock, GitHub stub, Resend capture |
| Auth | Clerk test instance **or** a local auth stub (documented switch) |

If no Clerk test instance is configured, E2E runs with a documented auth stub that injects a signed test token; this is explicitly a limitation because it does not exercise the real redirect flow. The real flow is verified manually per milestone.

## Journeys (18)

| # | Flow |
| --- | --- |
| E1 | Sign in → onboarding → create organisation → create project |
| E2 | Connect Flagsmith with a valid token |
| E3 | Connect Flagsmith with an invalid token → field error |
| E4 | Install GitHub App → repo appears |
| E5 | Create release → risk analysis renders |
| E6 | Start release → stage 1 % applying → verifying → verified |
| E7 | Watch a healthy window → decision pass |
| E8 | Request approval for 10 % → approver email captured |
| E9 | Approve → stage advances |
| E10 | Reject → release paused with reason |
| E11 | Regression window → block → paused |
| E12 | Rollback to previous stage → provider state 5 % |
| E13 | Kill switch with reason → feature disabled |
| E14 | Drift detected → banner and pause |
| E15 | View autopsy → timeline and evidence present |
| E16 | Change role → permissions update on reload |
| E17 | Revoke API key → ingest returns 401 |
| E18 | Sign out → protected route redirects to login |

## Rules

- Selectors: `getByRole`/`getByLabel`; test ids only for charts.
- No arbitrary waits; wait on visible state assertions.
- Each test seeds its own organisation to stay independent.
- Screenshots and traces on failure; video off.
- Retries: 1 in CI, 0 locally.

## Determinism

Time-dependent flows use the backend's test clock endpoint (enabled only when `APP_ENV=local`) to advance windows instead of waiting. A release advance E2E therefore completes in seconds, not minutes.

## What E2E does not cover

- Visual regression (manual review).
- Provider real behaviour (mock only).
- Load or concurrency.

## Acceptance criteria

- 18 journeys pass on `main` nightly.
- No journey exceeds 60 s.
- Failures produce a trace artefact linked in CI.

## Related documents

- [testing-strategy](testing-strategy.md)
- [rollout-safety-testing](rollout-safety-testing.md)
