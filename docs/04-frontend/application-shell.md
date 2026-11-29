# Application Shell

## Purpose

Specify the persistent chrome: sidebar, topbar, org/project context, status indicators, command palette and notification surfaces.

## Scope

Shell components and their data. Layout grid in [layout-system](layout-system.md).

## Structure

```text
<AppShell>
  <Sidebar />           240/64, collapsible
  <div main>
    <Topbar />          48, sticky
    <main>              route outlet, max 1440, padding 24
  </div>
  <CommandPalette />    lazy, ⌘K
  <Toaster />
</AppShell>
```

## Sidebar

| Element | Data | Behaviour |
| --- | --- | --- |
| Org switcher | `/me.organizations` | opens popover list; "Create organisation" for owners |
| Nav sections | static + permission filter | active item = `surface-raised` + 2 px accent bar |
| Approval badge | `/approvals?status=pending` count | danger if any overdue (past 80 % TTL) |
| Drift badge | active drift count | warning |
| Environment chip | build env (`production`/`staging`) | danger outline in production |
| Collapse toggle | local preference | icon-only at 64 px with tooltips |
| User menu | `/me.user` | profile, settings, sign out |

## Topbar

| Slot | Content |
| --- | --- |
| Left | breadcrumbs (route-derived) |
| Center | palette trigger (`Search or jump to… ⌘K`), 280 px, muted |
| Right | system status dot (from `/health` aggregate via `GET /api/v1/system-status`), notifications bell, avatar |

Status dot semantics: green = all services ready; amber = degraded (Redis or email down); red = a required service unavailable; grey = unknown (fetch failed). Tooltip lists each service.

## Project context

`/app/projects/:projectId` and child routes set an active project in `OrgProvider`. Child routes without a project param (`/app/releases`) show "All projects" and a project filter chip. Context is displayed in the page micro-label, never in the topbar, to avoid two competing breadcrumbs.

## Notifications

Bell opens a drawer with the last 20 audit events relevant to the user (approvals requested, releases paused, drift). Each item deep-links. No unread counts persisted server-side in v1; the drawer is derived from recent events.

## Command palette integration

Actions exposed: navigate (all permitted routes), create release, advance/pause current release, open approval, copy integration status. Each action shows the exact target and required permission; forbidden actions are omitted, not disabled.

## Offline and degraded banner

A top strip appears when any of: `/health/ready` failing, telemetry stale > 4 × window, WebSocket-free polling failing repeatedly. Copy: "Telemetry delayed — data last received 12:04 UTC. Actions still available." Never block actions because of a banner.

## Onboarding shell

Public auth routes use a minimal centred shell (no sidebar): logo, 440 px card, footer links (terms, privacy, status). Invitation acceptance uses the same shell with org context in the copy.

## Dependencies

[navigation-and-routing](navigation-and-routing.md).

## Acceptance criteria

- Sidebar and topbar never scroll with content.
- Status dot reflects real `/health` values; grey when unknown.
- Palette opens in ≤ 100 ms and lists only permitted actions.

## Related documents

- [component-library](component-library.md)
- [screens/auth](screens/auth.md)
