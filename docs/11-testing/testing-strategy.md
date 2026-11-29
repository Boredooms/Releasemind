# Testing Strategy

## Purpose

Define the test pyramid, what each level proves, and the scenarios the release must not ship without.

## Scope

All automated and manual verification.

## Pyramid

| Level | Tooling | Scope | Target runtime |
| --- | --- | --- | --- |
| Unit | `cargo test`, Vitest | pure logic, transitions, metrics | < 30 s |
| Integration | `sqlx::test`, testcontainers-less Postgres via CI service, test Redis | repositories, outbox, handlers | < 3 min |
| Contract | schema fixtures + `schemars`/`ts-rs` | API ↔ client, provider payloads | < 1 min |
| API | `axum` test router + HTTP | status codes, permissions, idempotency | < 2 min |
| Database | migrations + constraints | FKs, checks, RLS, indexes | < 2 min |
| Frontend | RTL | components, hooks, forms | < 60 s |
| E2E | Playwright | user journeys | < 5 min |
| Resilience | load, chaos, security | limits, failure, isolation | nightly |

## What each level must not do

- Unit tests do not hit the network.
- Integration tests do not mock the database (that is what unit tests are for).
- E2E does not assert visual details (that is a review task).
- No test asserts on log text.

## Required scenarios (20)

| # | Scenario | Level | Evidence |
| --- | --- | --- | --- |
| S1 | Create project and release | API | row + audit |
| S2 | Risk analysis with change context | Integration | risk fields set |
| S3 | Stage 1 % apply + verification success | Integration | provider state verified |
| S4 | Verification mismatch blocks advance | Integration | 409 + audit |
| S5 | Approval required for 10 % | API | 202 + email record |
| S6 | Approval approve/reject/expire | Unit + API | transitions + audit |
| S7 | Self-approval rejected | API | 403 |
| S8 | Guardrail pass on healthy window | Unit | decision `pass` |
| S9 | Guardrail block on regression | Unit | decision `block` |
| S10 | Insufficient samples → unknown | Unit | `unknown` |
| S11 | Auto-advance disabled | Unit | no advance |
| S12 | Pause and resume | API | state + audit |
| S13 | Rollback to previous stage | Integration | provider state 5 % |
| S14 | Kill switch disables feature | Integration | disabled verified |
| S15 | Drift detection pauses release | Integration | drift row + pause |
| S16 | Telemetry ingest dedupe and attribution | Integration | counts |
| S17 | Cross-tenant access returns 404 | API | matrix |
| S18 | Webhook signature rejection | API | 401, no writes |
| S19 | Outbox relay survives restart | Integration | job completes once |
| S20 | Full demo journey end to end | E2E | release completed |

Every scenario has a named test; the CI report maps id → test name so coverage is auditable rather than implied.

## Gates

| Gate | Requirement |
| --- | --- |
| PR | unit + affected integration + typecheck + lint |
| Merge to main | all of the above + contract + frontend |
| Nightly | E2E + load + security + chaos |
| Release | all green + manual acceptance checklist |

## Flakiness policy

A flaky test is quarantined within 24 h with an owner and a deadline; it may not be deleted. Playwright retries are 1 in CI and 0 locally so flakes surface.

## Coverage expectations

Line coverage is a signal, not a gate: orchestrator ≥ 80 %, control-plane ≥ 70 %, frontend ≥ 60 % on hooks/stores. Excluded: generated code, migrations.

## Test data

See [test-data-management](test-data-management.md). No production data in tests, ever.

## Acceptance criteria

- All 20 scenarios have an automated test (except S20's manual acceptance companion).
- Gates enforced in CI.
- No test writes to a shared environment.

## Related documents

- [end-to-end-testing](end-to-end-testing.md)
- [test-data-management](test-data-management.md)
