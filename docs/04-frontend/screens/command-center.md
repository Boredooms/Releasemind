# Screen — Command Center (`/app`)

## Purpose

The operator's home: what needs attention now, what is live, and whether production is healthy — in one screen, without navigation.

## Target user

Release manager (primary), approver (secondary, arrives to act on approvals), admin (monitors), developer/viewer (read-only).

## Information hierarchy

1. **Attention queue** — approvals expiring, blocked releases, drift. Highest priority, top-left.
2. **Active releases** — exposure and stage per release.
3. **Production health** — error rate against threshold for the selected project.
4. **Recent events** — the last 10 release events.

## Layout

```text
[ micro: PAYFLOW · PRODUCTION ]  Command Center        [Refresh] [New release]
last updated 12:04:31 UTC · 2 releases running

[ 2 Active ] [ 1 Awaiting approval ] [ 1 Blocked ] [ 96% guardrail pass ]

┌─ Attention (span 5) ────────────┬─ Production health (span 7) ─────────┐
│ ! Approval expires in 40m       │ error rate, last 6h, threshold 2.0%  │
│   Payment Engine V2 → 10%       │ [chart]                              │
│ × Payment V2 paused — BLOCK     │                                      │
│   payment_failure_rate 2.4%     │ Exposure distribution (bar)          │
└─────────────────────────────────┴──────────────────────────────────────┘

Active releases (table)
| Release | Project | Stage | Exposure | Health | Updated | Next action |

Recent events (timeline, 10)
```

## Components

`AttentionQueue`, `StatStrip`, `ChartFrame(ErrorRateSeries)`, `ChartFrame(ExposureDistribution)`, `DataTable(active releases)`, `ReleaseTimeline(compact)`, `EmptyState(first-run checklist)`, `RefreshButton`, `UpdatedTimestamp`.

## Data requirements

| Field | Source |
| --- | --- |
| Pending approvals (count, nearest expiry) | `GET /approvals?status=pending` |
| Blocked releases with failing check | `GET /releases?status=paused` + `GET /decisions?result=block` |
| Active releases (stage, exposure, health) | `GET /releases?status=running&status=awaiting_approval` |
| Error rate series | `GET /projects/{id}/dashboard` (aggregated) or `/releases/{id}/telemetry` per release |
| Drift count | `GET /integrations?status=drift` |
| Recent events | `GET /audit-logs?limit=10` (scoped to org/project) |

Use a single `GET /projects/{id}/dashboard` aggregate when a project is selected to avoid 4 requests.

## API dependencies

- `GET /api/v1/projects/{id}/dashboard` (composite: counts, active releases, health series, recent events)
- `GET /api/v1/approvals?status=pending`
- `GET /api/v1/releases?status=running`

## Loading state

Skeleton: stat strip with 4 blocks, two chart frames with axis placeholders, table with 5 rows. Preserve exact heights. No spinner.

## Empty state

First-run: a single checklist card (create project → connect Flagsmith → connect GitHub → create release) replacing all panels. Steady-state empty (org with project but no releases): "No releases yet — create one from a merged pull request" with one primary action, and the health chart still renders if telemetry exists (labelled application-wide).

## Error state

- Dashboard endpoint fails: panel "Could not load the dashboard" + code + Retry; navigation remains usable.
- Partial failure: charts render independently; a failed panel shows its own error; stat strip shows `—` with tooltip.

## Permission requirements

`project:read`. All users with a membership can view. Action buttons appear only with `release:create`. Viewers see no action bar, only "View" links.

## Responsive behaviour

| Width | Layout |
| --- | --- |
| ≥1280 | 5/7 split, 4-up stats |
| 1024–1279 | stacked attention above charts, 2-up stats |
| 768–1023 | single column, table → cards |
| <768 | single column, charts 160 px, attention list prioritised first |

## User interactions

- Clicking an attention item navigates to the exact surface (approval detail, release detail with the failing check focused).
- Stat tiles link to filtered lists (`/app/releases?status=paused`).
- Refresh button refetches `dashboard` + `approvals`; timestamp updates.
- Warning banners are not dismissible while the condition holds.
- Command palette accessible with ⌘K.

## Acceptance criteria

- Four questions answerable without scrolling at 1440×900 for a project with active releases.
- Attention queue never shows more than 5 items; "View all" links to the relevant list.
- Numbers show window and source; synthetic data shows the badge.
- No fake zero: unknown metrics render `—`.
- Empty and error states implemented per spec.
