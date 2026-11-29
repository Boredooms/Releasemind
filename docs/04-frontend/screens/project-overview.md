# Screens — Projects

Covers: **Project list** (`/app/projects`), **Project overview** (`/app/projects/:projectId`).

## 1. Project list

- **Purpose:** choose a project or create one; see connection readiness at a glance.
- **Target user:** all; create requires `project:create`.
- **Hierarchy:** page title + New project → table of projects (name, repository, Flagsmith environment, active releases, status) → empty state.
- **Layout:** `T-list`; filter chips: `Connection status`, `Has active release`.
- **Components:** `DataTable`, `ConnectionBadges` (Flagsmith ●, GitHub ●), `EmptyState`, `NewProjectButton`.
- **Data:** `GET /projects` → `[{ id, name, slug, repository_full_name, flagsmith_project_name, flagsmith_environment, active_releases, integrations_status }]`.
- **APIs:** `GET /projects`, `POST /projects`.
- **Loading:** 6 skeleton rows.
- **Empty:** "No projects yet. Create one to connect your repository and Flagsmith project."
- **Error:** panel + retry; creation errors inline in the dialog.
- **Permissions:** `project:read`; create gated by `project:create`.
- **Responsive:** table → cards with name, repo, status badges.
- **Interactions:** row click opens overview; overflow menu has "Open repository", "Copy project id" (mono, with toast).
- **Acceptance:** connection badges reflect `integrations_status` truthfully; a project with a missing integration shows an amber badge and the needed action.

## 2. Project overview

- **Purpose:** the project's operating picture: releases, environment mapping, integration health, and recent activity.
- **Target user:** release manager, admin.
- **Hierarchy:** page header (project name, environment chip, repo) → readiness checklist (only when incomplete) → active releases + metrics → recent decisions → integration panel.
- **Layout:** `T-summary`; 8/4 split below the stat strip.
- **Components:** `PageHeader`, `ReadinessChecklist`, `StatStrip` (active releases, awaiting approval, guardrail pass rate, open incidents), `ReleaseTable`, `DecisionList`, `IntegrationStatusCard`, `EnvironmentMap`.
- **Data:** project, environment mapping, counts, last 5 decisions, integration status with `last_checked_at`.
- **APIs:** `GET /projects/{id}`, `GET /releases?project_id=`, `GET /decisions?project_id=`, `GET /integrations?project_id=`.
- **Loading:** header instant from cache; body skeletons by panel.
- **Empty:** no releases → "Create the first release" with the checks needed first.
- **Error:** per-panel errors; a failed project fetch renders the 404 panel.
- **Permissions:** `project:read`. Integration actions require `integration:manage` and render as "Ask an admin" otherwise.
- **Responsive:** environment map and integration card stack below content; stat strip 2-up at 768, 1-up below.
- **Interactions:** environment chip opens a read-only mapping popover (Flagsmith environment ↔ ReleaseMind environment); "Re-check connection" triggers a validation call and updates the timestamp.
- **Acceptance:** every incomplete integration is visible with its consequence ("releases cannot apply without a Flagsmith mapping"); statistics match the release list filters.
