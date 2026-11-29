# Screens — Onboarding

Covers: **Organisation onboarding**, **Project onboarding**.

## 1. Organisation onboarding (`/app/organizations`)

- **Purpose:** create the tenant and set the first admin, without a marketing tour.
- **Target user:** owner, first user of the workspace.
- **Information hierarchy:** what an organisation is in one line → name field → slug preview → create; below, existing organisations if the user belongs to several.
- **Layout:** two-column on ≥1024: left 480 px form, right 360 px "What you get" list (three factual bullets: projects, releases, audit). Single column below.
- **Components:** `OrgForm`, `SlugPreview`, `OrgList`, `ChecklistCard`.
- **Data:** `GET /api/v1/organizations` (user's orgs), `POST /api/v1/organizations { name }`.
- **APIs:** `POST /organizations`, then `POST /projects` next step.
- **Loading:** create button "Creating…" with disabled fields; slug computed client-side with server confirmation.
- **Empty:** first-run copy "No workspace yet. Create one to connect Flagsmith and start a release."
- **Error:** duplicate slug → inline suggestion; auth expired → banner + retry.
- **Permissions:** any authenticated user can create one organisation; subsequent creation requires `owner`/`admin` in an existing org.
- **Responsive:** bullets list collapses under the form.
- **Interactions:** Enter submits; slug auto-derives from name until manually edited.
- **Acceptance:** created org becomes active; creator is `owner`; user lands on project onboarding.

## 2. Project onboarding (`/app/projects/new`)

- **Purpose:** create the project and connect the two required integrations.
- **Target user:** admin, release manager setting up a project.
- **Information hierarchy:** three-step wizard with explicit progress: **1 Project → 2 Flagsmith → 3 GitHub**. Each step is skippable with a stated consequence.
- **Layout:** `T-form`, 640 px, sticky footer with Back/Continue. Right rail (≥1280) shows a live checklist with completion states.
- **Components:** `Wizard`, `StepIndicator`, `ProjectForm`, `FlagsmithConnectForm`, `GithubInstallPanel`, `ChecklistCard`, `ConsequenceNote`.
- **Data:** `POST /projects`, `POST /integrations/flagsmith`, `GET /projects/{id}/flags`, GitHub installation URL from `GET /integrations/github/install-url`.
- **APIs:** as above; each step's success updates the checklist.
- **Loading:** connection test shows a 3-state indicator (testing → connected → failed) with the exact error.
- **Empty:** step 2 lists discovered Flagsmith projects; empty means "No projects found for this token".
- **Error:** invalid token → field error with link to Flagsmith docs; GitHub app not installed → "Install the app" button (opens new tab) and "I've installed it — check again".
- **Permissions:** `project:create` + `integration:manage`. A release manager without integration rights sees step 2 as "Ask an admin" with a copyable request.
- **Responsive:** checklist moves below form; wizard steps remain sequential.
- **Interactions:** steps can be revisited before finishing; leaving mid-wizard warns once; the project is created at step 1 completion so later steps are resumable.
- **Acceptance:** project exists after step 1; step 2 stores a validated integration; step 3 records the installation; the checklist state matches server truth on reload.

## Shared rules

- No confetti, no "You're all set!" screens; completion routes directly to the next useful surface (Command Center, or Create release if a Flagsmith mapping exists).
- Every skipped step appears as an actionable checklist item on the Command Center until resolved.
- Copy never claims a connection is working unless a validation call succeeded.

## Related documents

- [project-overview](project-overview.md)
- [settings](settings.md)
- [flagsmith-integration](../../07-integrations/flagsmith-integration.md)
