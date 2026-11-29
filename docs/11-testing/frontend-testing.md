# Frontend Testing

## Purpose

Define component and hook testing with Vitest and React Testing Library.

## Scope

Frontend unit/integration tests (E2E separate).

## Setup

| Item | Choice |
| --- | --- |
| Runner | Vitest |
| DOM | jsdom |
| Library | React Testing Library + `user-event` |
| Network | MSW handlers mirroring the OpenAPI contract |
| A11y | `vitest-axe` on key components |

## What to test

| Layer | Examples |
| --- | --- |
| Primitives | Button disabled state, Input error linking, Badge status mapping |
| Composites | StatusBadge for all 17 statuses, GuardrailTable pass/fail/unknown rows |
| Forms | Zod messages, submit disabled, server error mapping |
| Hooks | `usePermission`, `useReleaseFilters`, `usePolling` |
| Stores | org switch resets, optimistic advance reverts on 409 |
| Screens | command center empty/loading/error/ready states |

## Query rules

- Prefer `getByRole`/`getByLabelText`; `data-testid` only for non-semantic hooks (charts).
- Never assert on CSS class names or colours — assert on accessible names and text.
- Assert `aria-*` where the design relies on it (e.g. `aria-live` for decision updates).

## Accessibility tests

Run `axe` on: Command Center, Release Detail, Approvals panel, Settings members table. Fail on violations of `serious` or `critical` impact.

## Visual assertions

Charts are tested by their accessible summary text ("P95 280 ms, threshold 500 ms"), not by pixels. Pixel comparison is deliberately out of scope.

## MSW handlers

Handlers derive from the same fixtures as contract tests, so a schema change breaks both, not just one. A handler for an error state exists for every mutation (409, 403, 500).

## Coverage

60 % lines on `features/**` and `lib/**`; no threshold on presentational primitives.

## Anti-patterns

- Snapshotting whole screens.
- Testing library internals through component internals.
- Awaiting arbitrary timeouts instead of `findBy*`.

## Acceptance criteria

- Every stateful screen has loading/empty/error/ready tests.
- Axe checks run in CI.
- No test asserts colours.

## Related documents

- [end-to-end-testing](end-to-end-testing.md)
- [accessibility](../04-frontend/accessibility.md)
