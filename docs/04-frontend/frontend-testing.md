# Frontend Testing

## Purpose

Define the frontend test pyramid, tooling, coverage expectations and fixtures.

## Scope

`apps/web` tests. System-level tests in [11-testing](../11-testing/testing-strategy.md).

## Tools

| Tool | Use |
| --- | --- |
| Vitest | unit and component |
| React Testing Library | behaviour-oriented component tests |
| MSW | API mocking at network level |
| Playwright | E2E for critical flows |
| axe-core | accessibility assertions |
| Storybook-style fixtures (optional) | visual states |

## Pyramid

| Level | Count target | Scope |
| --- | --- | --- |
| Unit | many | formatters, guards, permission helpers, Zod schemas |
| Component | ~1 per composite | states, interactions, a11y roles |
| Route | 1 per route | loading/empty/error/permission/data with MSW |
| E2E | 12 critical flows | real backend in staging |

## Required component tests

| Component | Assertions |
| --- | --- |
| `MetricCard` | unknown renders `—`, synthetic badge, threshold caption |
| `StageRail` | arrow keys, `aria-current`, blocked reason |
| `GuardrailTable` | pass/fail/unknown rows, comparator text |
| `ApproveButton` | disabled until reason, label states outcome |
| `DataTable` | sort, density, empty state, pagination |
| `ConfirmDialog` | typed confirmation required for kill switch |
| `ErrorPanel` | code visible, retry calls handler |
| `ChartFrame` | accessible alternative present |

## Route tests

Each route renders with MSW handlers for: success, empty, error, forbidden. Assert the designed state per [design-principles](design-principles.md) UX-01.

## E2E flows (Playwright)

1. Sign in → Command Center.
2. Create release → appears in list.
3. Start release → stage applying → active (mocked or staging backend).
4. Approve pending approval → stage authorized.
5. Guardrail block → paused banner.
6. Rollback request → confirmation → rolled back.
7. Kill switch with typed confirmation.
8. Org switch resets context and caches.
9. Viewer sees no action buttons; direct route → 403 page.
10. Filters persist in URL after reload.
11. Command palette navigates to a release.
12. Error page renders on unknown route.

## Fixtures

`features/<area>/__fixtures__/` with typed builders:

```ts
export const release = buildRelease({ status: 'running', current_percentage: 10 });
```

Builders must produce schema-valid objects; a fixture test validates them against Zod schemas so fixtures cannot drift.

## Coverage

| Area | Target |
| --- | --- |
| `lib/` | 90 % lines |
| `features/**/api` | 80 % |
| components | behavioural coverage of every documented state |
| routes | every route has ≥ 1 test |

Coverage is a floor, not a goal; untested states are the real defect.

## Accessibility tests

- `axe` in each component test (`expect(await axe(container)).toHaveNoViolations()`).
- Playwright: page-level axe on the 8 primary routes.
- Keyboard walkthrough script for approval and release detail.

## Performance tests

- Lighthouse CI on `/login` and `/app` with budgets from [frontend-architecture](frontend-architecture.md).
- Chart render benchmark with 400 points.

## Determinism

- Frozen clock (`vi.setSystemTime`) for relative time assertions.
- No network calls outside MSW.
- No snapshots of full pages; snapshot only error bodies and small components.

## Dependencies

[frontend-architecture](frontend-architecture.md).

## Acceptance criteria

- `pnpm test` green with no unhandled rejection warnings.
- Every route has success/empty/error/forbidden coverage.
- axe reports zero serious violations.

## Related documents

- [end-to-end-testing](../11-testing/end-to-end-testing.md)
- [accessibility](accessibility.md)
