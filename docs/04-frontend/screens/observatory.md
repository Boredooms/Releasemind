# Screens — Release Observatory

Covers: **Observatory index** (`/app/observatory`), **Telemetry detail** (`/app/observatory/:releaseId`).

## 1. Observatory index

- **Purpose:** compare live releases by health at a glance and jump into the one that needs attention.
- **Target user:** release manager, SRE, approver.
- **Hierarchy:** filter (project, status, source) → release health cards (one per running release) → incidents strip.
- **Layout:** responsive card grid (3-up ≥1440, 2-up ≥1024, 1-up below), each card 280 px.
- **Components:** `HealthCard` (release, exposure, sparkline with threshold, checks passed n/n, last window age), `SourceBadge`, `IncidentStrip`, `FilterChips`.
- **Data:** `GET /releases?status=running` + `GET /releases/{id}/health` per card (batched via a single `GET /observatory` aggregate).
- **APIs:** `GET /api/v1/observatory` (aggregate), `GET /releases/{id}/health`.
- **Loading:** 6 skeleton cards with chart placeholder.
- **Empty:** "No running releases. Start a release to see live evidence."
- **Error:** per-card error state "Health unavailable" with timestamp; page-level error only when the aggregate fails.
- **Permissions:** `release:read`.
- **Responsive:** card grid changes; sparkline height fixed 56 px.
- **Interactions:** card click → telemetry detail; hover sparkline shows window tooltip.
- **Acceptance:** cards never show a chart without at least one attributed window; stale windows (> 2 × window length) show an amber "stale" badge.

## 2. Telemetry detail

- **Purpose:** the evidence view: metrics over time, attributed to this release and exposure, with control comparison and guardrail outcomes.
- **Target user:** release manager, approver deciding, incident reviewer.
- **Hierarchy:**
  1. Header: release, stage, exposure, window selector (last 30 m / 1 h / 6 h / stage).
  2. Guardrail status strip: checks passed / failed / unknown.
  3. Primary chart: error rate with threshold and annotations.
  4. Secondary: latency percentiles, request volume, exposure distribution.
  5. Control vs treatment comparison table.
  6. Window table with per-window sample counts and decisions.

- **Layout:** `T-full`; charts in 2-up grid; table full width below.
- **Components:** `RangeSelector`, `GuardrailStrip`, `ChartFrame(ErrorRateSeries)`, `ChartFrame(LatencyPercentiles)`, `ChartFrame(ExposureDistribution)`, `CompareTable`, `WindowTable`, `SourceBadge`, `StaleDataNotice`.
- **Data:** per window `{ window_start, window_end, count_total, count_success, error_rate, payment_failure_rate, p50, p95, p99, treatment_count, control_count, decision, sufficient, source }`.
- **APIs:** `GET /releases/{id}/telemetry?range=&compare=true`, `GET /releases/{id}/health`.
- **Loading:** chart frames with axes and "Loading windows…"; table skeleton.
- **Empty:** "No attributed events for this release." + how to send events + the telemetry key shortcut. Never render a zero line.
- **Error:** telemetry service unavailable → cached last window shown with explicit staleness; retry button.
- **Permissions:** `release:read`.
- **Responsive:** charts stack; annotations collapse to a legend list; table → per-window cards.
- **Interactions:** brush to zoom; clicking a window row filters the decision detail; toggle control series; expand annotations; "View decision" per window.
- **Acceptance:** every displayed number reconciles with `telemetry_windows`; unknown/stale states explicit; synthetic windows labelled; accessible data table available for each chart.

## Data-honesty rules

- Application-wide metrics are never shown as release evidence; if displayed, they carry an "application-wide" label and are visually separated.
- Control series only appears when `control_count > 0`.
- Percentiles show the sample count they were computed from.
