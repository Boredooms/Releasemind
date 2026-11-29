# Screens — Release Detail and Timeline

## 1. Release detail (`/app/releases/:releaseId`)

- **Purpose:** the single place to understand and operate one release: stage, evidence, verification and next action.
- **Target user:** release manager (operate), approver (decide), developer/viewer (read).
- **Information hierarchy:**
  1. Header: name, environment chip, status badge, current exposure, last updated.
  2. Stage rail — where we are in 1→100.
  3. Primary action for the current stage (Start / Request approval / Advance / Resume / Rollback).
  4. Evidence: latest decision with per-check values.
  5. Verification record with probe results and provider read-back.
  6. Recent events.

- **Layout:** `T-detail` 8/4. Main: header, stage rail, action bar, tabs (`Evidence`, `Telemetry`, `Verification`, `Changes`). Rail: release facts (risk, owner, PR, feature, segment, policy summary, window), plus "Next stage" card with its requirements.
- **Components:** `PageHeader`, `StageRail`, `ActionBar`, `GuardrailTable`, `VerificationPanel`, `ProbeTable`, `ReleaseFacts`, `NextStageCard`, `Tabs`, `ReleaseTimeline(compact)`, `ConsequenceNote`.
- **Data:**
  - release: `{ name, status, current_stage, current_percentage, target_percentage, risk_level, owner, environment, flagsmith_feature, flagsmith_segment, policy_snapshot_hash }`
  - latest decision: `{ result, checks[], window, evaluated_at, inputs_hash }`
  - verification: `{ desired, observed, verified_at, probes: [{ identity_id, expected, actual }] }`
- **APIs:** `GET /releases/{id}`, `GET /decisions?release_id=`, `GET /releases/{id}/telemetry`, `POST /releases/{id}/start|advance|pause|resume|rollback|verify-flags`, `POST /releases/{id}/approve|reject`.
- **Loading:** header from cache if navigated from list; rail skeletons; stage rail renders immediately from known stages (labels known, statuses pending).
- **Empty:** no decision yet → "Waiting for the first telemetry window (closes at 12:10 UTC)"; no verification yet → "Not yet applied — verification runs after approval."
- **Error:** failed release fetch → 404 panel with back link; action failure → inline panel above the rail with code and retry; verification mismatch → danger panel showing desired vs observed diff and a "Reconcile" action (permission `release:advance`).
- **Permissions:** view `release:read`; actions per [route-permissions](../route-permissions.md). Blocked actions render disabled with the required permission named.
- **Responsive:** rail becomes an accordion under the action bar; stage rail becomes vertical stepper; action bar sticks to the bottom on <1024.
- **Interactions:**
  - Clicking a completed stage opens its evidence drawer.
  - Advance opens the approval dialog when policy requires, prefilled with from/to and the latest metrics; the confirm button reads "Request approval to advance to 10 %".
  - Pause requires a reason (min 10 chars).
  - While `applying`, actions disable and a progress line reads "Applying 10 % — verifying" with a 3 s poll.
  - `?tab=` deep-links the tab.
- **Acceptance:** status, exposure and verification always reflect server truth; no action appears that the state machine would reject — the UI mirrors the legal transitions; a successful advance shows "Applying" then "Verified" only after `verified_at`.

## 2. Release timeline (`/app/releases/:releaseId/timeline`)

- **Purpose:** a complete chronological, filterable record for review and audit.
- **Target user:** release manager, auditor, incident reviewer.
- **Hierarchy:** header with release identity → filter row (event type, actor, result) → grouped timeline by day → load more.
- **Layout:** `T-list` single column, max 880 px, left time gutter (90 px) + event card.
- **Components:** `TimelineGroup`, `EventCard`, `ActorChip`, `EventFilters`, `Pagination`, `ExportCsvButton`.
- **Data:** `GET /releases/{id}/timeline?cursor=&types=` → `[{ id, occurred_at, type, actor, summary, details, correlation_id }]`.
- **APIs:** `GET /releases/{id}/timeline`, `GET /audit-logs/export?release_id=`.
- **Loading:** 10 skeleton event cards.
- **Empty:** "No events yet — the timeline starts when the release does."
- **Error:** inline retry preserving position.
- **Permissions:** `release:read`; export requires `audit:read`.
- **Responsive:** time gutter moves above the event; details collapse behind "Show details".
- **Interactions:** clicking an event with a provider operation opens the operation drawer (request id, status, verification); `?event=` scrolls and highlights; filter changes update URL.
- **Acceptance:** events are ordered strictly by `occurred_at` then `id`; every state change appears exactly once; export contains the same rows as the visible filter.
