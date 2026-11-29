# Chaos Testing

## Purpose

Prove that the system degrades safely when dependencies fail.

## Scope

Deliberate failure injection in staging.

## Experiments

| ID | Injection | Expected |
| --- | --- | --- |
| C1 | Kill control-plane mid-request | in-flight fails; no partial state; retry succeeds |
| C2 | Provider returns 500 for 2 min | retries then `integration.timeout`; no "applied" state |
| C3 | Provider returns stale split | verification `mismatch`; release paused |
| C4 | Redis unavailable | limiter falls back; forwarding continues; alert |
| C5 | DB connection lost 30 s | requests 503; pool recovers; health reflects it |
| C6 | Orchestrator restart mid-command | job resumes from outbox; no duplicate provider write |
| C7 | Worker killed during window close | window closes once after recovery |
| C8 | Clock jump forward 10 min | windows close but decisions do not double-advance |
| C9 | Slow provider (3 s) | timeout classification; breaker opens |
| C10 | Network partition to Flagsmith | breaker opens; releases pause; UI shows unreachable |

## Method

- Injections are code paths in test builds (`provider_mock.fail(…)`, `db.pause()`), not infrastructure chaos tooling — deliberate, because the goal is verifying our reactions, not the platform's.
- Each experiment asserts **product state**, not just errors: no stage advanced, no `verified=true`, audit row present, incident created where specified.

## Invariants to assert after every experiment

1. No stage advances without a verified provider state.
2. Exactly one outbox event per intended operation.
3. Audit trail complete for whatever happened.
4. No 500 with a stack trace exposed.
5. UI shows a truthful state (paused/unknown), never a green badge.

## Cadence

Nightly for C1–C7; C8–C10 before each milestone (they are harder to automate safely).

## Recording

Each run logs the injection, duration, observed behaviour and any invariant violation. Violations become bugs with a regression test.

## Acceptance criteria

- C1–C7 automated and green nightly.
- All five invariants asserted.
- Every violation has a follow-up test.

## Related documents

- [failure-runbooks](../14-operations/failure-runbooks.md)
- [resilience-strategy](../02-architecture/resilience-strategy.md)
