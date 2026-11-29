# Screens — Integrations, Team, Settings, Errors

Covers: **Integration management** (`/app/integrations`), **GitHub connection**, **Flagsmith connection**, **Team management** (`/app/team`), **Roles and permissions** (`/app/team/roles`), **API keys** (`/app/settings/api-keys`), **Audit logs** (`/app/audit`), **Organisation settings** (`/app/settings`), **User settings** (`/app/settings/profile`), **Error pages** (`/403`, `/404`, `/500`).

## 1. Integration management

- **Purpose:** connect, validate and monitor the external providers a release depends on.
- **Target user:** admin, owner.
- **Hierarchy:** cards per provider (Flagsmith, GitHub) with status, last checked, scopes, actions; below, a health table of recent provider calls.
- **Layout:** 2-up card grid + table.
- **Components:** `IntegrationCard`, `StatusBadge`, `ScopeList`, `ProviderCallTable`, `ConnectButton`, `DisconnectDialog`.
- **Data:** `GET /integrations` → `{ id, provider, status, last_checked_at, metadata, error }`.
- **APIs:** `GET /integrations`, `DELETE /integrations/{id}`, provider-specific connect routes.
- **Loading:** card skeletons.
- **Empty:** "No integrations connected" with the two connect actions.
- **Error:** `invalid_credentials` → card in danger state with "Reconnect"; `unreachable` → warning with retry and last success time.
- **Permissions:** `integration:manage`; others see status read-only.
- **Responsive:** cards stack; table → list.
- **Interactions:** "Test connection" revalidates; disconnect requires typing the provider name and explains impact on active releases (they pause).
- **Acceptance:** secrets never displayed; status reflects the last real validation; disconnect impact stated before confirming.

## 2. GitHub connection

- **Purpose:** install the GitHub App and select repositories.
- **Hierarchy:** step 1 install → step 2 repository access → step 3 webhook status.
- **Components:** `InstallPanel` (external link), `RepoList` with toggles, `WebhookStatus`.
- **Data:** `GET /integrations/github` → installation id, account, repositories, last webhook at.
- **APIs:** `GET /integrations`, `POST /integrations/github/refresh`, install URL endpoint.
- **States:** not installed, installed-no-repos, installed-ok, webhook failing (no delivery in 24 h when events expected).
- **Error:** installation pending → "Waiting for GitHub to confirm" with polling every 5 s for 60 s.
- **Permissions:** `integration:manage`.
- **Acceptance:** repository selection persists; webhook status shows last delivery timestamp and signature validity count.

## 3. Flagsmith connection

- **Purpose:** connect organisation token, select project and environment.
- **Hierarchy:** token input → validate → project select → environment select → confirmation with discovered feature/segment counts.
- **Components:** `TokenForm`, `ValidateIndicator`, `ProjectSelect`, `EnvironmentSelect`, `DiscoverySummary`.
- **APIs:** `POST /integrations/flagsmith`, `GET /integrations/flagsmith`.
- **States:** validating, invalid token (401 from provider), valid but no projects, connected.
- **Security copy:** "The token is stored encrypted and never sent to the browser again." Masked display shows last 4 characters.
- **Permissions:** `integration:manage`.
- **Acceptance:** token validated against the provider before saving; invalid tokens produce the provider's error class, not a generic failure; environment mapping is explicit.

## 4. Team management

- **Purpose:** invite members, assign roles, remove access.
- **Hierarchy:** summary (members by role) → invite button → member table (name, email, role, joined, last active) → pending invitations.
- **Components:** `InviteDialog`, `RoleSelect`, `MemberTable`, `PendingInvitationRow`, `RemoveDialog`.
- **APIs:** `GET /organizations/{id}/members`, `POST /organizations/{id}/invitations`, `PATCH …/members/{memberId}`, `DELETE …/members/{memberId}`.
- **States:** loading, empty (only owner — "Invite your team"), error, permission denied.
- **Rules:** last owner cannot be demoted (server 409, UI disables with explanation); role change confirms with the permission delta.
- **Permissions:** `member:invite` to view actions; `member:update_role` to change roles.
- **Acceptance:** invitation resend available; role change immediately affects the member's next request; removing a member does not delete their audit history.

## 5. Roles and permissions

- **Purpose:** make the permission model legible.
- **Hierarchy:** role cards → permission matrix table (permission × role) → explanation of resource rules (self-approval, last owner).
- **Components:** `RoleCard`, `PermissionMatrix`, `RuleNote`.
- **Data:** static matrix mirrored from [api-authorization](../../05-api/api-authorization.md); server-provided role list.
- **Permissions:** `org:read`.
- **Acceptance:** matrix matches the API document exactly (parity test).

## 6. API keys

- **Purpose:** issue telemetry keys for customer applications.
- **Hierarchy:** explanation → key table (name, prefix, created, last used, status) → create dialog → one-time reveal.
- **Components:** `KeyTable`, `CreateKeyDialog`, `OneTimeSecret` (copy + "I've stored it"), `RevokeDialog`.
- **APIs:** `GET /projects/{id}/api-keys`, `POST /projects/{id}/api-keys`, `DELETE …/api-keys/{keyId}`.
- **States:** empty ("No keys. Create one to send telemetry."), created (one-time visible), revoked.
- **Security:** full key shown once, never retrievable; revoke is immediate.
- **Permissions:** `apikey:manage`.
- **Acceptance:** the key cannot be re-read after closing the dialog; last-used updates within one ingest cycle.

## 7. Audit logs

- **Purpose:** the immutable record of who did what.
- **Hierarchy:** filters (actor, action, resource, date) → table (time, actor, action, subject, result) → detail drawer with before/after JSON (redacted) → export.
- **Components:** `AuditTable`, `ActorChip`, `DiffViewer`, `ExportButton`.
- **APIs:** `GET /audit-logs`, `GET /audit-logs/export`.
- **States:** loading, empty ("No events match these filters"), error, export pending.
- **Permissions:** `audit:read`; export additionally requires the org setting.
- **Acceptance:** rows are append-only (no delete/edit affordances); export matches filters; times are UTC with local tooltip.

## 8. Organisation settings

- **Purpose:** org identity, defaults and danger zone.
- **Hierarchy:** name/slug → release policy defaults → security settings (self-approval, audit export) → danger zone (transfer ownership, delete organisation).
- **Components:** `SettingsForm`, `PolicyDefaultsForm`, `SecurityToggles`, `DangerZone`.
- **APIs:** `PATCH /organizations/{id}`, `DELETE /organizations/{id}`.
- **Permissions:** `org:update`, `org:delete`.
- **Acceptance:** destructive actions require typing the org slug; defaults apply only to new projects/releases.

## 9. User settings

- **Purpose:** personal preferences: theme, density, notifications, connected accounts (Clerk), sessions.
- **Components:** `PreferenceForm`, `SessionList`, `SignOutAll`.
- **Permissions:** self only.
- **Acceptance:** preferences persist locally/server-side per spec; no organisation data editable here.

## 10. Error pages

| Route | Content |
| --- | --- |
| `/403` | "You do not have access" + required permission + current role + "Ask an admin" copy |
| `/404` | "Not found" + the path + back to Command Center |
| `/500` | "Something went wrong" + request id + retry + status link |

All inside the app shell when authenticated, minimal shell when not. Never show stack traces. Each page offers a single primary action.
