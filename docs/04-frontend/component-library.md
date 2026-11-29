# Component Library

## Purpose

Inventory every component with its variants, states and accessibility notes, so implementation is mechanical.

## Scope

Component inventory. Contracts in [component-architecture](component-architecture.md).

## Primitives (shadcn/ui + Radix)

| Component | Variants | States | Notes |
| --- | --- | --- | --- |
| Button | primary, secondary, ghost, danger, link; sm/md | default, hover, focus, active, loading, disabled | loading keeps width; `aria-busy` |
| Input / Textarea | default, error | empty, focus, filled, invalid, disabled | label always external |
| Select / Combobox | single, multi | open, filtered, empty | Radix Select; virtualised above 200 items |
| Checkbox / Switch | — | checked, indeterminate, disabled | 44 px touch target on mobile |
| Badge | status, count, outline | — | text always present |
| Tooltip | — | — | never essential-only |
| Dialog | confirm, form, evidence | open, closing, submitting | focus trap |
| Drawer | detail, evidence, filter-sheet | open, closing | full-screen < 1024 |
| Tabs | underline, segmented | active, disabled | URL-synced when navigational |
| Toast | success, error, info | visible, dismissing | max 3 |
| Skeleton | line, block, table-row, chart | — | mirrors final layout |
| Breadcrumb | — | — | last item not a link |
| Command palette | — | idle, searching, empty | ⌘K |

## Composites

| Component | Props (key) | States | A11y |
| --- | --- | --- | --- |
| `PageHeader` | title, microLabel, status, actions, meta | — | `h1` landmark |
| `StatStrip` | items[] | loading, empty | list semantics |
| `MetricCard` | see component-architecture | loading, unknown, pass, fail, stale, synthetic | value + threshold read together |
| `StageRail` | stages[], activeId, onSelect | not-started, running, awaiting, blocked, verified | arrow-key navigation, `aria-current="step"` |
| `GuardrailTable` | checks[] | loading, pass, block, unknown | table with caption |
| `ApprovalCard` | approval, actor, policy | pending, expiring, decided, expired | status text |
| `EvidencePanel` | window, decision, probes | loading, empty, unknown | summary then details |
| `ReleaseTimeline` | events[], cursor | loading, empty, more | ordered list, time elements |
| `DataTable` | columns, rows, sort, density | loading, empty, error, filtered-empty | `aria-sort`, caption |
| `FilterChips` | filters[], onChange | none, active | removable buttons |
| `IntegrationCard` | integration | connected, invalid, unreachable, checking | status + last check |
| `DiffViewer` | desired, observed | match, drift | text diff with labels |
| `ChartFrame` | title, legend, data-alt | loading, empty, error | data table alternative |
| `ConfirmDialog` | consequence, requireText | idle, submitting | explicit consequence copy |
| `EmptyState` | icon, title, body, action, docLink | — | — |
| `ErrorPanel` | code, message, retryable, onRetry | — | code copyable |

## Charts (domain)

| Chart | Data contract |
| --- | --- |
| `RolloutTimeline` | stages with percentage, status, timestamps |
| `ExposureDistribution` | treatment/control counts per window |
| `ErrorRateSeries` | windows with rate + threshold |
| `LatencyPercentiles` | windows with p50/p95/p99 + threshold |
| `GuardrailStatusMatrix` | checks × windows pass/fail |
| `ApprovalTimeline` | requested/decided/expired events |
| `EventStream` | ordered release events |
| `ControlVsTreatment` | pairs per metric with delta |
| `IncidentCorrelation` | incident window over metric series |

Every chart requires: title, window range, source badge (real/synthetic), threshold line where applicable, empty state, and hidden data table.

## Naming

`PascalCase` files, one component per file, `index.ts` re-exports per folder. Domain components prefixed by domain (`ReleaseStageRail`) only when ambiguity is likely.

## Dependencies

[component-architecture](component-architecture.md).

## Acceptance criteria

- Every component in this table exists with the listed states reachable in fixtures.
- No component defines its own colours.

## Related documents

- [data-visualization-guidelines](data-visualization-guidelines.md)
- [accessibility](accessibility.md)
