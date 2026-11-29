# Screens — Decision Center and Approvals

Covers: **Decision Center** (`/app/decisions`), **Approval queue** (`/app/approvals`), **Approval detail** (`/app/approvals/:approvalId`).

## 1. Decision Center

- **Purpose:** every guardrail decision with its evidence, and the controls that follow from it (pause, resume, rollback).
- **Target user:** release manager, approver.
- **Hierarchy:** filter (release, result, stage, date) → decision table → selected decision panel (checks, inputs hash, window).
- **Layout:** `T-split` 380 px list + fluid detail; below 1024 the list is full width and detail opens in a drawer.
- **Components:** `DecisionList`, `ResultBadge` (PASS/BLOCK/UNKNOWN), `CheckTable`, `DecisionMeta` (window, sample count, inputs hash, evaluator version), `ActionGroup`.
- **Data:** `GET /decisions?release_id=&result=&cursor=` → `{ id, release_id, stage_id, result, checks[], window_start, window_end, sample_count, inputs_hash, evaluated_at }`.
- **APIs:** `GET /decisions`, `GET /releases/{id}`, `POST /releases/{id}/pause|resume|rollback`.
- **Loading:** list skeleton + detail placeholder.
- **Empty:** "No decisions yet — decisions appear when a telemetry window closes."
- **Error:** list error with retry; detail error keeps list usable.
- **Permissions:** `release:read` to view; actions per route permissions; UNKNOWN rows show no action, only "Waiting for evidence".
- **Responsive:** list/detail stack; check table → definition list.
- **Interactions:** selecting a row updates the detail and URL (`?decision=`); copy inputs hash; "Open release" navigation; "Pause release" appears only when the release is not paused.
- **Acceptance:** decision result is never recomputed client-side; checks display observed vs threshold with comparator; UNKNOWN explains the missing requirement (sample count or window).

## 2. Approval queue

- **Purpose:** the approver's work list, ordered by urgency.
- **Target user:** approver, admin, owner.
- **Hierarchy:** summary ("3 pending · 1 expiring within 2 h") → filters (status, project, expiring) → table.
- **Layout:** `T-list`.
- **Components:** `DataTable`, `ExpiryCountdown`, `StatusBadge`, `ProjectChip`, `EmptyState`.
- **Data:** `GET /approvals?status=pending|decided|expired`.
- **APIs:** `GET /approvals`, `POST /approvals/{id}/approve|reject`, `POST /releases/{id}/approve|reject`.
- **Loading:** 5 skeleton rows.
- **Empty:** "Nothing waiting for you." + explanation of when approvals appear; if the user lacks `approval:decide`, "You do not have approval rights — view only."
- **Error:** panel + retry; a failed decision keeps the row and shows inline error.
- **Permissions:** view `release:read`; decide `approval:decide`.
- **Responsive:** table → cards with release, target %, expiry countdown, and inline Approve/Reject (mobile keeps both, requiring the reason sheet).
- **Interactions:** row click opens detail; quick-approve opens the decision dialog (reason required); sorting by expiry ascending by default.
- **Acceptance:** expiring approvals are visually prioritised (warning under 4 h, danger under 1 h); decided approvals disappear from the pending default view.

## 3. Approval detail

- **Purpose:** give the approver everything needed to decide in under a minute, and record the decision with a reason.
- **Target user:** approver.
- **Hierarchy:**
  1. Decision statement: "Advance *Payment Engine V2* from 1 % to 10 % in Production" — the largest text on the page.
  2. Evidence summary: guardrail checks table with values and thresholds, window and sample count, source badge.
  3. Risk context: release risk level, changed files count, previous stage outcome.
  4. Policy: approver requirement, expiry, whether self-approval is allowed.
  5. Decision controls: reason field, Approve (primary), Reject (secondary destructive), both naming the outcome.

- **Layout:** `T-detail` 8/4. Main: statement, evidence, policy. Rail: requester, timeline of the stage, "what happens next" (write → verify → what if it fails).
- **Components:** `DecisionHeader`, `GuardrailTable`, `EvidenceMeta`, `RiskContext`, `PolicyNote`, `DecisionForm`, `StageHistory`, `WhatHappensNext`.
- **Data:** approval, release, latest decision, verification history, policy snapshot.
- **APIs:** `GET /approvals/{id}`, `POST /approvals/{id}/approve`, `POST /approvals/{id}/reject`, `GET /releases/{id}`.
- **Loading:** header from cache; evidence skeleton.
- **Empty:** no decision attached (approval created before evidence) → banner "Evidence incomplete — approval cannot be granted until a PASS decision exists" and Approve disabled.
- **Error:** expired → banner + "Request new approval"; already decided → read-only summary with decision; verification of the new state failing later is shown as a linked alert.
- **Permissions:** `approval:decide`; self-approval disabled by policy → button disabled with explanation naming the requester.
- **Responsive:** evidence table scrolls horizontally; decision controls sticky at the bottom.
- **Interactions:** reason required (min 10 chars) to enable either button; Approve opens a confirm dialog stating the exact provider change; after decision, the page becomes a read-only record and polls the release until `verified` or `failed`.
- **Acceptance:** the exact from/to percentages, environment, feature and segment are visible before approving; a decision is impossible without a reason; after approval the page shows the resulting verification state, not just "approved".
