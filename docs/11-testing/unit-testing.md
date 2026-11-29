# Unit Testing

## Purpose

Define what is unit-tested and how, in Rust and TypeScript.

## Scope

Pure logic tests.

## Rust

| Rule | Detail |
| --- | --- |
| Location | `#[cfg(test)] mod tests` beside the code, or `tests/` for crate-level |
| Async | `#[tokio::test]` only when needed |
| Fixtures | builders (`ReleaseBuilder`) instead of long literals |
| Clock | inject `Clock` trait; no `Utc::now()` in logic |
| Randomness | seeded PRNG |
| Coverage | transition table, guardrail evaluation, metric math, retry classification, validation |

Must-have unit suites:

- `release-state-machine`: every allowed and forbidden transition (17 states, T1–T13).
- `guardrail`: pass/block/unknown with boundary equality.
- `metric-calculation`: reference vectors, null handling, percentiles.
- `validation`: phone/email/percent/URL validators.
- `retry`: classification of provider errors and backoff sequence.
- `risk`: score bands and factor contributions.

## TypeScript

| Rule | Detail |
| --- | --- |
| Runner | Vitest, jsdom for components |
| Scope | hooks, stores, formatters, permission helpers |
| Mocking | `vi.mock` for network only; avoid mocking internal modules |
| Snapshots | avoid except for stable icon/label maps |

Must-have suites:

- `permissions` helper: role → capability matrix.
- `formatMetric`: null/zero/percent/ms formatting.
- `useReleaseFilters`: URL sync and defaults.
- Zustand stores: transitions and reset on org switch.

## Naming

`describe('<unit>')` / `it('<behaviour> when <condition>')`. Test names read as requirements.

## Anti-patterns

- Testing private helpers through five layers.
- Asserting implementation details (call counts) instead of outcomes.
- Time-dependent tests without a fixed clock.
- Shared mutable fixtures across tests.

## Speed budget

Rust unit suite < 30 s, frontend < 60 s. A slow unit test is a design smell (usually I/O in logic).

## Acceptance criteria

- Each must-have suite exists.
- No unit test performs network or filesystem I/O.
- Deterministic on repeated runs (10× locally).

## Related documents

- [integration-testing](integration-testing.md)
- [testing-strategy](testing-strategy.md)
