# Screens — Flagsmith Control Center

Covers: **Control Center** (`/app/flagsmith`), **Feature details** (`/app/flagsmith/features/:featureKey`), **Segment targeting** (`/app/flagsmith/segments/:segmentId`), **Rollout configuration** (`/app/flagsmith/rollout/:releaseId`).

## Design constraint

These screens **display** provider state. Editing happens through ReleaseMind releases and approved transitions — except where a documented administrative action exists. The UI must never imply direct editing of Flagsmith when the write path is the orchestrator.

## 1. Control Center

- **Purpose:** the provider mirror: which project/environment is connected, what features exist, their observed states, and any drift.
- **Target user:** admin, platform engineer; read-only for others.
- **Hierarchy:** connection summary (project, environment, last verified) → drift banner → feature inventory table → segment list.
- **Layout:** `T-list` with a summary header; 8/4 when a feature is selected (drawer instead by default).
- **Components:** `ConnectionSummary`, `DriftBanner`, `DataTable(features)`, `SegmentTable`, `StateBadge`, `DriftDiff`, `RecheckButton`.
- **Data:** `GET /projects/{id}/flags`, `GET /projects/{id}/segments`, integration status, drift records.
- **APIs:** `GET /integrations/flagsmith`, `GET /projects/{id}/flags`, `GET /projects/{id}/segments`.
- **Loading:** table skeleton; connection summary shows cached values with "as of" timestamp.
- **Empty:** not connected → full-page `ConnectionRequired` panel with "Connect Flagsmith" (admin) or "Ask an admin".
- **Error:** provider unreachable → warning banner "Showing last known state from 12:01 UTC"; stale data is explicitly labelled, never silently presented as current.
- **Permissions:** `project:read` to view; `integration:manage` to reconnect; drift reconcile requires `release:advance`.
- **Responsive:** feature table collapses to list with name + state + drift icon.
- **Interactions:** row opens feature detail; "Re-check now" triggers a live read (rate-limited to 1/min) and updates the timestamp; drift row shows a diff popover.
- **Acceptance:** observed state always carries a timestamp; drift never appears without a computed diff; no control suggests editing a flag directly.

## 2. Feature details

- **Purpose:** everything about one feature in the mapped environment: default state, segment overrides, identity overrides count, releases referencing it, history.
- **Target user:** admin, release manager.
- **Hierarchy:** identity header (key, type, environment) → environment default (read-only, with "why" note) → segment overrides table → releases using this feature → recent provider operations.
- **Layout:** `T-detail`; rail shows metadata (created, updated, tags) and a "Referenced by" list.
- **Components:** `FeatureHeader`, `StateBadge`, `OverrideTable`, `ReleaseReferenceList`, `OperationHistory`, `CopyableKey`.
- **Data:** feature state per environment, overrides, referencing releases, operations.
- **APIs:** `GET /projects/{id}/flags?feature_key=`, `GET /releases?feature_key=`.
- **Loading:** header + skeleton overrides.
- **Empty:** no overrides → "No segment overrides in this environment. The environment default applies to everyone."
- **Error:** feature not found in provider → "Feature missing in Flagsmith" with a link to the provider and a warning that releases referencing it will pause.
- **Permissions:** `project:read`.
- **Responsive:** rail stacks; override table becomes definition list.
- **Interactions:** copy key; navigate to referencing release; open segment drawer.
- **Acceptance:** default state and overrides match the last verified read; no stale value without a timestamp.

## 3. Segment targeting

- **Purpose:** show how canary targeting is configured and what it currently produces.
- **Target user:** admin, release manager; editing via release transitions.
- **Hierarchy:** segment identity → rule list (conditions, percentage split) → feature override → probe evaluation results → the release that controls this segment.
- **Layout:** `T-detail`; main column rules; rail probe results.
- **Components:** `RuleList`, `PercentageSplitBar`, `FeatureOverrideCard`, `ProbeTable`, `OwnedByReleaseCard`.
- **Data:** segment rules, split percentage, override, probes from last verification.
- **APIs:** `GET /projects/{id}/segments`, `GET /releases/{id}/verify-flags` (rerun).
- **Loading:** skeleton rules; probes show "running" rows.
- **Empty:** no probes yet → "Verification runs when a stage applies this segment."
- **Error:** probe call failure → panel with retry; partial results show pass/fail counts.
- **Permissions:** view `project:read`; "Re-run verification" requires `release:advance`.
- **Responsive:** split bar full width; probes table → list.
- **Interactions:** hover a rule to see its raw provider representation (read-only, monospace); "Open in Flagsmith" external link (documented, opens new tab).
- **Acceptance:** displayed percentage equals the last verified value or is marked unverified; probes show at least 8/10 passing for a verified stage, and outside-split identities never pass.

## 4. Rollout configuration

- **Purpose:** plan or review the stage ladder for a release, with thresholds per stage.
- **Target user:** release manager, admin (`policy:manage` to edit).
- **Hierarchy:** current ladder visualisation → per-stage editable thresholds (draft/ready only) → what each stage requires (approval, window, sample minimum) → save.
- **Layout:** `T-form` with a stage list of rows: percentage, window, min samples, max failure, max p95, approval required (locked true when policy requires).
- **Components:** `StageTable`, `ThresholdInput`, `InheritanceBadge`, `ValidationSummary`, `SaveBar`.
- **Data:** release stages, release policy, org defaults.
- **APIs:** `PATCH /releases/{id}/stages` (draft/ready only), `PATCH /releases/{id}/policy`.
- **Loading:** form skeleton with disabled inputs.
- **Empty:** no stages → must add at least one ending at 100 %.
- **Error:** after `running`, the form is read-only with an explanation; save conflicts (`412`) show current values and require reload.
- **Permissions:** `policy:manage`; others see read-only with "Ask an admin to change thresholds".
- **Responsive:** stage rows become cards; numeric inputs full width.
- **Interactions:** "inherit" toggle per threshold; global "apply to all later stages" action with confirmation.
- **Acceptance:** editing after start is impossible; each stage shows whether approval is required; validation prevents non-ascending percentages and missing terminal stage.
