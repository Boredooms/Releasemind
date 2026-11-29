# Dashboard Design

## Purpose

Define how the Command Center and other dashboards compose information: priority order, cards, chart placement and refresh behaviour.

## Scope

Dashboard composition. Screen specifics in [screens/command-center](screens/command-center.md).

## Priority order

A release-tool dashboard answers four questions in this order:

1. **What needs me now?** (approvals, blocks, drift)
2. **What is live?** (active releases and exposure)
3. **Is anything unhealthy?** (guardrail failures, incidents)
4. **What changed recently?** (timeline, completions)

Any information that does not serve one of these is removed.

## Command Center layout

```text
┌──────────────────────────────────────────────────────────────┐
│ Page header: PROJECT CONTEXT · Command Center · status dot    │
├──────────────────────────────────────────────────────────────┤
│ [ Active releases 2 ] [ Awaiting approval 1 ] [ Blocked 1 ]   │
│ [ Guardrail pass rate 96% ]                                   │
├───────────────────────────────┬──────────────────────────────┤
│ Attention queue (list)        │ Production health (chart)     │
│ - Approval expiring in 40m    │  error rate 6h + threshold    │
│ - Payment V2 paused (BLOCK)   │                               │
│ - Drift on checkout_v3        │  ─────────────────────────    │
│                               │ Exposure distribution (bar)   │
├───────────────────────────────┴──────────────────────────────┤
│ Active releases table (stage, exposure, health, next action)  │
├──────────────────────────────────────────────────────────────┤
│ Recent events (timeline, 10)                                  │
└──────────────────────────────────────────────────────────────┘
```

## Rules

1. The attention queue is never empty-looking: when nothing needs action it states "All clear — 2 releases running normally" plus the last verified timestamp.
2. Numbers in the stat strip are links to filtered lists.
3. No chart without a threshold or comparison; a bare line is decoration.
4. Maximum two charts above the fold; deeper analysis lives in Observatory.
5. Every metric shows its window ("last 30 m") and source badge.
6. Refresh: manual button + 60 s background refetch with a visible "Updated 12:04" label; no silent updates that change a number under the cursor.

## Project overview variant

Same skeleton with project-scoped data, plus a "Connect integrations" checklist card when any required integration is missing.

## Anti-patterns

| Banned | Alternative |
| --- | --- |
| 6+ KPI cards in a row | 3–4 meaningful stats + a table |
| Pie charts | horizontal bars with counts |
| Dual-axis charts | separate aligned charts |
| Auto-rotating carousels | static lists |
| Gauge dials | threshold row in a table |

## Empty and first-run

A brand-new organisation sees a single **first-run checklist** (create project → connect Flagsmith → connect GitHub → create release), not empty charts. Charts appear once a release exists.

## Performance

- Dashboards fetch one aggregate endpoint (`GET /projects/{id}/dashboard`) plus at most two list endpoints.
- Charts render only when data is present; skeletons reserve exact height.
- Background refetch never re-mounts charts (stable keys).

## Dependencies

[data-visualization-guidelines](data-visualization-guidelines.md).

## Acceptance criteria

- Four questions answerable without scrolling on 1440×900.
- No dashboard view exceeds 3 data requests on mount.
- Empty state is the checklist, not blank panels.

## Related documents

- [screens/command-center](screens/command-center.md)
- [screens/observatory](screens/observatory.md)
