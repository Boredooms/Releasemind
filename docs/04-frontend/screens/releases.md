# Screens — Release List and Creation

## 1. Release list (`/app/releases`)

- **Purpose:** find, filter and triage releases; the operational index of the platform.
- **Target user:** all roles; creation gated.
- **Hierarchy:** title + primary "New release" → filter bar (status, project, risk, owner, date) → table → pagination.
- **Layout:** `T-list`; table is the page.
- **Components:** `FilterChips`, `DataTable`, `StatusBadge`, `ExposureCell` (stage n of m + %), `HealthDot` + label, `RelativeTime`, `Pagination`.
- **Data:** `GET /releases?status&project_id&risk_level&q&cursor&limit`.
- **APIs:** `GET /releases`, `GET /projects` (for filter options).
- **Loading:** 8 skeleton rows matching column widths.
- **Empty:** "No releases yet" + create action; filtered empty: "No releases match these filters" + Clear filters.
- **Error:** panel + retry, filters preserved.
- **Permissions:** `release:read`.
- **Responsive:** column priority — name, stage, status always; health ≥768; risk/updated ≥1024; below 768 rows become cards.
- **Interactions:** row opens detail; status chip toggles filters; sorting on `created_at`, `updated_at`, `risk`; selection checkboxes deferred (bulk actions not in v1).
- **Acceptance:** URL fully describes view; reload restores it; empty vs filtered-empty distinguished.

## 2. Create release (`/app/releases/new`)

- **Purpose:** assemble a release from a code change, a Flagsmith feature and a rollout plan, with risk visible before committing.
- **Target user:** release manager, admin.
- **Hierarchy (4 steps, single page with stepper):**
  1. **Change** — select project, source (PR / commit / manual), shows changed files summary and risk preview.
  2. **Feature** — choose Flagsmith environment, feature, segment; shows current provider state (read-only) and drift warning if present.
  3. **Rollout** — stage editor (default 1, 5, 10, 25, 50, 100), window length, per-stage threshold overrides.
  4. **Policy** — approvals, TTL, rollback mode, kill switch availability; shows inherited org/project defaults with an "override" affordance.
- **Layout:** `T-form` 720 px max, sticky footer (`Create release` disabled until valid). Right rail: live summary (project, feature, segments, stage count, estimated duration, risk).
- **Components:** `Wizard`, `ChangePicker`, `RiskSummary`, `FeaturePicker`, `SegmentPicker`, `ProviderStateReadout`, `StageEditor`, `ThresholdForm`, `PolicyForm`, `SummaryRail`, `ConsequenceNote`.
- **Data:** project, PRs (`GET /projects/{id}/changes`), flags, segments, default policy (`GET /projects/{id}/policy`), risk preview (`POST /releases/preview-risk`).
- **APIs:** `POST /releases`, then redirect to detail; `POST /releases/{id}/analyze` triggered automatically after creation.
- **Loading:** feature/segment lists show inline skeleton; "Create release" shows "Creating…" and cannot double-submit (`Idempotency-Key`).
- **Empty:** no PRs → offer "Create from commit" or "Create manually"; no flags → explain that the Flagsmith project must contain a feature and link to the Flagsmith connection screen.
- **Error:** validation errors per field with summary; provider-state read failure shows "Current Flagsmith state unavailable" and blocks creation only if the feature mapping cannot be verified.
- **Permissions:** `release:create`; policy editing within the form requires `policy:manage` (otherwise fields are read-only with inherited values).
- **Responsive:** rail moves below; stage editor becomes vertical list; step navigation uses Back/Continue only (no tabs).
- **Interactions:** stage percentages validated live (ascending, ends at 100); removing a stage resequences positions; leaving with unsaved changes prompts once; risk preview recomputes on change selection.
- **Acceptance:** created release contains exactly the configured stages and policy snapshot; no provider write occurs at creation; the risk score shown matches the stored score after analysis.
