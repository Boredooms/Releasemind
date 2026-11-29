# Frontend Design Specification

This is the authoritative visual and interaction specification for ReleaseMind. Every screen document in [screens/](screens/command-center.md) inherits it. `DESIGN.md` at the repository root is the short entry point that points here.

## 1. Visual identity

ReleaseMind should read as **precision instrument**, not marketing site. The reference objects are a compiler diagnostic pane, an oscilloscope, a flight checklist: dark, exact, legible under load, with colour reserved for meaning.

| Attribute | Decision |
| --- | --- |
| Mood | Calm, technical, dense, trustworthy |
| Density | High information density with deliberate grouping; never airy marketing spacing |
| Surface treatment | Layered charcoal planes separated by 1 px borders, not shadows |
| Accent discipline | Green only for verified/healthy; amber for attention; red for danger; blue-grey for interactive |
| Decoration | None beyond hairline borders, 1 px separators and a subtle 2 % noise-free gradient in the shell header |
| Motion | Functional only: state change, disclosure, navigation |
| Personality | Zero mascots, zero illustrations, zero purple gradients, zero glassmorphism |

## 2. Design philosophy

1. **Evidence is the hero.** Every chart, badge and number is a fact from the API, never decorative filler.
2. **One primary action per view.** The stage rail's next action is always the visually strongest control.
3. **State is always explicit.** Loading, empty, unknown, degraded, forbidden are designed states, not fallbacks.
4. **Colour is semantic, never decorative.** If it is green, it means verified healthy.
5. **Density scales with confidence.** Summary surfaces are calm; detail surfaces are dense tables.
6. **No ambiguity in numbers.** Always pair a metric with its threshold and window.
7. **The interface never implies control it does not have.** A disabled action states why.

## 3. Design tokens

Tokens are CSS variables in `styles/tokens.css`, consumed by Tailwind `theme.extend` (see [design-tokens](design-tokens.md)).

```text
--rm-bg-base        #0B0D10   app background
--rm-bg-subtle      #101317   page background
--rm-surface        #14181D   card surface
--rm-surface-raised #1A1F26   popovers, active rows
--rm-surface-inset  #0E1114   code, metric wells
--rm-border        #242A31   default border
--rm-border-strong #313943   emphasised divider
--rm-text          #E6E9ED   primary text
--rm-text-muted    #9AA4B2   secondary
--rm-text-faint    #6B7480   tertiary, disabled
--rm-accent        #4F7CFF   interactive focus/selection (blue-grey)
--rm-success       #3FB950   healthy, verified
--rm-warning       #D29922   attention, approaching threshold
--rm-danger        #F85149   breach, blocked, rollback
--rm-neutral       #8B949E   unknown, not applicable
```

Rules: components reference semantic tokens only (`--rm-success`), never raw hex. Light theme overrides the same variables (see §3 of [colour-system](colour-system.md)).

## 4. Colour variables and usage contract

| Token | Allowed uses | Forbidden uses |
| --- | --- | --- |
| success | healthy badge, verified icon, passing guardrail row, rollout advanced marker | primary buttons, links |
| warning | approaching threshold, stale data, approval expiring < 2 h | error states |
| danger | breach, blocked, rollback, destructive buttons | generic emphasis |
| neutral | unknown, insufficient data, skipped stage | "everything is fine" states |
| accent | focus ring, selected nav item, chart crosshair | success semantics |

Every coloured element also carries text or an icon: colour alone never conveys state (WCAG 1.4.1).

## 5. Typography scale

Font: **Inter** (UI), **JetBrains Mono** (numbers, identifiers, log lines, percentages in dense contexts).

| Token | Size / line-height | Weight | Use |
| --- | --- | --- | --- |
| `display` | 32/38 | 600 | page hero metric only |
| `h1` | 22/28 | 600 | page title |
| `h2` | 17/24 | 600 | section title |
| `h3` | 14/20 | 600 | card title |
| `body` | 13.5/20 | 400 | default text |
| `small` | 12/16 | 400 | table meta, captions |
| `micro` | 11/14 | 500, +0.02em, uppercase | labels, table headers |
| `mono-num` | 13/18 tabular-nums | 500 | metrics, percentages |

Rules: maximum two weights per view (400/600); tabular numerals for every aligned number; no text below 11 px; truncation with tooltip rather than wrapping in tables.

## 6. Spacing scale

4 px base: `0, 2, 4, 8, 12, 16, 20, 24, 32, 40, 48, 64`. Component rhythm:

| Context | Spacing |
| --- | --- |
| Icon ↔ label | 8 |
| Inside button | 12 × 8 |
| Card padding | 16 (compact 12) |
| Between cards | 12 |
| Section gap | 24 |
| Page padding | 24 (desktop), 16 (tablet), 12 (mobile) |
| Table cell | 10 vertical, 12 horizontal |

## 7. Grid system

- Shell: fixed 240 px sidebar (collapsible to 64), fluid content, max content width 1440 px.
- Content grid: 12 columns, 24 px gutter, 8 px min row gap.
- Detail pages: two-column split 8/4 (content/evidence rail) above 1280 px; stacked below.
- Metric rows: 4-up ≥ 1280, 2-up 768–1279, 1-up < 768.

## 8. Sidebar

- Width 240, collapsed 64, state persisted per user.
- Sections: **Operate** (Command Center, Releases, Observatory, Decisions), **Control** (Flagsmith, Experiments), **Learn** (Incidents, Autopsy, Memory), **Admin** (Integrations, Team, Audit, Settings).
- Item: 32 px height, 8 px radius, icon 16 px + label 13 px, active = `surface-raised` + 2 px left accent bar.
- Badges: pending approvals count (danger if > 0 and overdue), drift count (warning).
- Bottom: org switcher, user menu, environment badge (`PRODUCTION` in danger-toned outline).

## 9. Top navigation

- 48 px height, sticky, 1 px bottom border.
- Left: breadcrumbs. Center: command palette trigger (`⌘K`). Right: environment chip, status dot (all-systems indicator from `/health`), notifications, avatar.
- No global search bar; search lives in the palette to keep the bar quiet.

## 10. Breadcrumbs

`Org / Project / Releases / Payment Engine V2`. Max 4 levels, middle truncated with tooltip. Always ends with the current page as text, not a link. Derived from route params, never hardcoded.

## 11. Page headers

Structure: micro-label (context, e.g. `PRODUCTION · PAYFLOW`), h1 title, status badge, one-line subtitle with last-updated timestamp, right-aligned primary action group (max 2 visible + overflow menu).

## 12. Tables

- Header: `micro` uppercase, `surface-inset`, sticky within scroll container.
- Rows 40 px, hover `surface-raised`, selected left-border accent.
- Numbers right-aligned, tabular; states as badges; timestamps relative with absolute tooltip.
- Density toggle (comfortable/compact) persisted.
- Empty table shows the designed empty state, not bare headers.
- Max 200 rows per page; cursor pagination with "Load more", never infinite scroll on audit surfaces.

## 13. Cards

- Radius 8, 1 px border, `surface`, padding 16.
- Title row: h3 + optional badge + overflow menu.
- No drop shadows. Elevation only for overlays.
- Metric card: label (micro), value (24/28 mono), delta vs previous window, threshold caption.

## 14. Charts

- Height 200 (inline) / 280 (primary).
- Grid: horizontal only, `border` at 40 % opacity; no vertical grid.
- Axis labels 11 px `text-faint`; y-axis unit in the label, not repeated per tick.
- Line 1.5 px; treatment series `accent`, control `text-muted` dashed, threshold line `danger` dashed with label.
- Tooltip: window time, exposed count, value, threshold, pass/fail.
- Never render a chart with zero attributed points; show "No attributed data" instead.

## 15. Filters

- Inline chip row under the page header; each chip removable; "Clear all" appears when > 1 active.
- Filter state lives in URL search params (shareable, restorable).
- Advanced filters in a popover with Apply/Cancel; no auto-apply that refetches mid-typing (300 ms debounce on text only).

## 16. Command palette

- `⌘K` / `Ctrl+K` opens; fuzzy search over: pages, releases (by name/id), projects, features, actions permitted to the user.
- Sections: Navigate, Actions, Recent.
- Actions are permission-filtered and show the target explicitly ("Advance Payment Engine V2 to 10 %").
- Destructive actions require the confirmation dialog, never execute directly.
- Keyboard: ↑↓ navigate, ↵ run, Esc close, focus trapped, returns focus to trigger.

## 17. Modal patterns

- Width 480 (confirm), 640 (form), 880 (evidence review).
- Radix Dialog with focus trap, `aria-labelledby`, Esc close unless `preventClose` during a submitting mutation.
- Title + one-sentence consequence statement + body + footer (secondary left, primary right).
- Destructive modals require typing the release name for irreversible operations (kill switch, rollback with `disable_feature`).

## 18. Drawers

- Right-side, 420 px (detail) / 560 px (evidence), full height, overlays content, keeps list context.
- Used for: release quick view, event detail, approval summary, feature detail.
- Header sticky with close; body scrolls; footer actions sticky.
- On < 1024 px the drawer becomes a full-screen sheet.

## 19. Tooltips

- 4 px offset, `surface-raised`, 1 px border, 12 px text, max 280 px width, 300 ms delay, 0 ms close.
- Never the only source of essential information; always paired with visible text or `aria-label`.
- Never on disabled buttons — use a wrapper span so hover works, and explain inline instead.

## 20. Toasts

- Bottom-right, max 3 stacked, auto-dismiss 5 s (errors 8 s, manual dismiss always).
- Types: success (with "View" link), error (with code + "Copy details"), info.
- Commands that are accepted asynchronously use an **inline** state change plus a toast "Advance accepted — applying"; completion arrives via data refresh, not a toast.

## 21. Loading skeletons

- Skeletons mirror final layout exactly (same heights) to prevent shift.
- Tables: 8 shimmer rows; charts: axis frame + empty plot with "Loading window…"; detail: header lines + 3 cards.
- No spinners on full pages except initial route chunk load.
- Skeletons cap at 10 s then switch to an error state with retry.

## 22. Empty states

Every empty state has: icon (16 px, muted), one-line explanation of *why* it is empty, the primary action, and a secondary doc link.

| Surface | Empty copy pattern |
| --- | --- |
| Releases | "No releases yet. Create one from a merged PR." |
| Approvals | "Nothing waiting. Approvals appear when a stage needs authorisation." |
| Telemetry | "No attributed events. Send events with `release_id` to see evidence." |
| Audit | "No events match these filters." + Clear filters |

## 23. Error states

- Inline panel with: what failed, the error code (mono, copyable), whether it is retryable, and a retry button.
- 403 shows the required permission and who can grant it.
- 404 shows the resource type and a back link.
- Never show a raw stack trace or provider body.

## 24. Success states

- Verified operations: green check + "Verified at 12:04:31" + link to the provider record.
- Success must be *earned*: the badge only appears when `verified_at` exists. Optimistic UI may show "Applying…" but never "Applied".

## 25. Warning states

- Amber banner for: stale telemetry, approval expiring, drift resolved manually, integration degraded.
- Warning banners are dismissible only when the condition is informational; conditional warnings (drift) are not dismissible while true.

## 26. Responsive behaviour

| Breakpoint | Behaviour |
| --- | --- |
| ≥ 1440 | full shell, 8/4 split, 4-up metrics |
| 1280–1439 | sidebar icons + labels, 2-up metrics |
| 1024–1279 | sidebar collapsed, split stacks |
| 768–1023 | off-canvas sidebar, single column, tables → card rows |
| < 768 | read-mostly; commands require confirmation; charts 160 px |

Tables below 768 px switch to a stacked definition list per row (label/value), keeping numbers mono.

## 27. Keyboard navigation

- Full operation without a pointer: Tab order follows visual order; skip link to main; sidebar reachable via `[`.
- Stage rail: arrow keys move between stages, Enter opens detail.
- Tables: `j/k` row navigation optional (documented in shortcuts overlay `?`).
- Dialogs trap focus; Esc closes; focus returns to trigger.
- Shortcuts: `⌘K` palette, `g r` releases, `g c` command center, `a` approve when permitted on an approval page, `?` shortcuts.

## 28. Accessibility

- WCAG 2.2 AA: contrast ≥ 4.5:1 body, 3:1 large text and UI borders carrying meaning.
- Every icon-only button has `aria-label`.
- Live regions announce async status changes ("Stage advanced to 10 percent, verification pending").
- Charts have an adjacent data table (visually hidden on desktop, expandable on mobile) — required, not optional.
- Reduced motion honoured: all transitions ≤ 0 ms when `prefers-reduced-motion`.

## 29. Motion and transitions

| Interaction | Duration | Easing |
| --- | --- | --- |
| Hover/focus colour | 120 ms | ease-out |
| Popover/dialog enter | 160 ms, 4 px rise + fade | cubic-bezier(0.2, 0, 0, 1) |
| Drawer | 200 ms slide | same |
| Sidebar collapse | 180 ms width | same |
| Stage rail fill | 400 ms | same |
| Number change | 200 ms opacity crossfade, no counting animation | — |

Forbidden: parallax, scroll-jacking, looping ambient animation, bouncing, gradient shimmer beyond skeleton.

## 30. Component interaction contracts

| Component | Contract |
| --- | --- |
| `StageRail` | Clicking a completed stage opens evidence; the next eligible stage is the only actionable one; blocked stages show the blocking reason on hover and in a detail popover |
| `GuardrailTable` | Each row shows metric, observed, threshold, comparator, status; status is derived, never hand-set |
| `ApproveButton` | Disabled until a reason is entered; label states the exact outcome ("Approve 10 % exposure") |
| `CommandButton` | Submits once, locks for the request duration, shows accepted/progress state, never double-submits |
| `EnvironmentChip` | Production is always danger-toned; copy actions require confirmation |
| `DataTable` | Sorting client-side only under 200 rows; server-side otherwise; selection clears on filter change |
| `MetricCard` | Requires `value`, `unit`, `threshold`, `windowStart`, `source` (real/synthetic); renders "—" with tooltip when unknown |

## Screen coverage

Every screen specification lives under [screens/](screens/command-center.md) and must reference this document. Deviations require a documented amendment here.

## Dependencies

[design-tokens](design-tokens.md), [colour-system](colour-system.md), [accessibility](accessibility.md).

## Acceptance criteria

- A visual review checks all 30 sections against the implementation.
- No component uses a raw hex value; token audit passes.
- Every state in §21–§25 exists in Storybook-style fixtures and is reachable by URL or flag.
