# Screens — Incidents, Autopsy, Memory

Covers: **Incident list** (`/app/incidents`), **Incident detail** (`/app/incidents/:incidentId`), **Release Autopsy** (`/app/autopsy/:releaseId`), **Release Memory** (`/app/memory`).

## 1. Incident list

- **Purpose:** track degradations correlated to releases.
- **Target user:** release manager, SRE, admin.
- **Hierarchy:** summary counts (open, investigating, resolved) → filters (severity, status, project) → table.
- **Layout:** `T-list`.
- **Components:** `DataTable`, `SeverityBadge`, `StatusBadge`, `ReleaseLink`, `DurationCell`.
- **Data:** `GET /incidents?status=&severity=` → `{ id, title, severity, status, release_id, started_at, resolved_at, guardrail_check }`.
- **APIs:** `GET /incidents`.
- **Loading:** 5 skeleton rows.
- **Empty:** "No incidents recorded. An incident is created when a guardrail blocks a release or is opened manually."
- **Error:** panel + retry.
- **Permissions:** `release:read`.
- **Responsive:** table → cards.
- **Interactions:** row opens detail; release link navigates; sort by started_at.
- **Acceptance:** severity uses danger for critical only; resolved incidents show duration.

## 2. Incident detail

- **Purpose:** one incident's facts: trigger, window, exposure at failure, actions taken, recovery.
- **Target user:** SRE, release manager, auditor.
- **Hierarchy:** header (title, severity, status, duration) → trigger card (release, check, observed vs threshold) → metric chart around the incident window → action timeline → recovery and verification → linked autopsy.
- **Layout:** `T-detail` 8/4.
- **Components:** `IncidentHeader`, `TriggerCard`, `ChartFrame(IncidentCorrelation)`, `ActionTimeline`, `RecoveryPanel`, `AutopsyLink`.
- **Data:** incident, linked release, decision, telemetry window, audit events in range.
- **APIs:** `GET /incidents/{id}`, `GET /releases/{id}/telemetry`, `GET /audit-logs?incident_id=`.
- **Loading:** header + skeleton chart.
- **Empty:** no metric data → "Telemetry unavailable for this window" with reason.
- **Error:** inline panels; the incident record remains readable even if telemetry fails.
- **Permissions:** `release:read`; resolution requires `release:pause` or admin.
- **Responsive:** rail stacks; chart full width.
- **Interactions:** mark resolved (with summary, required); open autopsy; copy incident id; jump to failing decision.
- **Acceptance:** the trigger card always names the exact check and values; exposure at failure is shown; resolution requires a written summary.

## 3. Release Autopsy

- **Purpose:** reconstruct a release's outcome as a report: what happened, in what order, with what evidence, and what the system decided.
- **Target user:** incident reviewer, auditor, engineering leadership.
- **Hierarchy:** report header (release, outcome, window) → executive summary (3–5 factual lines) → timeline → metric evidence → decisions and approvals → provider operations → lessons/recommendations (human-authored, optional).
- **Layout:** `T-detail` document style; print-friendly (single column, no rail).
- **Components:** `ReportHeader`, `SummaryBlock`, `ReleaseTimeline(full)`, `EvidenceCharts`, `DecisionSummary`, `OperationTable`, `NotesEditor`, `ExportButton`.
- **Data:** `GET /releases/{id}/autopsy` → generated report structure with embedded metrics and events.
- **APIs:** `GET /releases/{id}/autopsy`, `POST /releases/{id}/autopsy/notes`, `GET /audit-logs/export`.
- **Loading:** section skeletons; report can render partially.
- **Empty:** release not finished → "Autopsy is available for running, rolled-back and completed releases." Running releases may generate a draft.
- **Error:** if telemetry is gone (retention), the report states "Telemetry expired for this window" rather than omitting silently.
- **Permissions:** `audit:read` to view; notes require `release:pause` or admin.
- **Responsive:** single column, charts 200 px, tables scroll.
- **Interactions:** export PDF/CSV (roadmap: PDF; v1 CSV + print); deep-link to each event; add notes.
- **Acceptance:** every claim in the summary is backed by a linked event or metric; numbers match the stored decisions; expiry is explicit.

## 4. Release Memory

- **Purpose:** turn history into planning input: similar past releases, their outcomes and failure modes.
- **Target user:** release manager planning a new release.
- **Hierarchy:** search/selector (feature, service, paths, risk) → similarity list with outcome → pattern summary (failure modes, threshold breaches) → "apply stricter thresholds" suggestion (informational).
- **Layout:** `T-split` filters + results; detail drawer.
- **Components:** `MemoryFilters`, `SimilarReleaseCard`, `OutcomeBadge`, `PatternSummary`, `ThresholdSuggestion`.
- **Data:** `GET /memory/similar?release_id=` or `?feature_key=&paths=` → ranked releases with outcome and contributing signals.
- **APIs:** `GET /memory/similar`, `GET /releases/{id}`.
- **Loading:** 4 skeleton cards.
- **Empty:** "Not enough history. Memory builds after a few releases."
- **Error:** panel + retry.
- **Permissions:** `release:read`.
- **Responsive:** list stacks above detail.
- **Interactions:** open release; copy suggested policy (does not apply automatically).
- **Acceptance:** suggestions are labelled advisory; no automatic policy change; similarity shows why each release matched.
