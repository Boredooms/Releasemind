# Accessibility

## Purpose

Define the accessibility standard and the concrete techniques used to meet it in a dense, dark, data-heavy application.

## Scope

All screens and components. Motion specifics in [animation-guidelines](animation-guidelines.md).

## Standard

WCAG 2.2 level AA. Additional product commitments:

- Full keyboard operation, including release commands and approvals.
- No time-limited interaction except approval expiry, which is a business rule and always surfaced with the remaining time.
- Charts always have a text/table alternative.

## Contrast

| Pair | Requirement |
| --- | --- |
| `text` on `surface` | ≥ 7:1 (achieved ~13:1) |
| `text-muted` on `surface` | ≥ 4.5:1 |
| `text-faint` | only non-essential content, ≥ 3:1 |
| Status text on status-subtle background | ≥ 4.5:1 |
| Focus ring vs adjacent background | ≥ 3:1 |

Focus ring: 2 px `accent`, 2 px offset, always visible (`:focus-visible`), never removed.

## Semantics

| Element | Requirement |
| --- | --- |
| Landmarks | `<nav>`, `<main>`, `<header>` present once each |
| Headings | h1 per page, no level skips |
| Tables | `<caption>` (visually hidden when title present), `<th scope>` |
| Status badges | text inside, not colour-only; `aria-label` with full state |
| Charts | role `img` with `aria-label` summary + adjacent data table |
| Timelines | `<ol>` with `<time datetime>` |
| Dialogs | `role="dialog"`, `aria-modal`, labelled, focus trapped |
| Live updates | `aria-live="polite"` for stage changes, `assertive` for blocks |

## Keyboard map

| Context | Keys |
| --- | --- |
| Global | Tab/Shift+Tab, `⌘K` palette, `?` shortcut help |
| Sidebar | Tab through items, `[` toggles sidebar |
| Stage rail | ← → move, Enter opens evidence |
| Tables | Tab to cell actions, `j/k` optional row nav |
| Dialogs | Esc close, Tab cycle, Enter submit (non-destructive only) |
| Drawers | Esc close, focus returns to trigger |

Skip link: first focusable element, "Skip to main content", visible on focus.

## Forms

- Label programmatically associated; placeholder never the label.
- Errors: `aria-describedby` referencing message, `aria-invalid="true"`, error text adjacent.
- Required fields marked in label text, not only with `*` and colour.
- Group fields with `<fieldset><legend>` in the create-release wizard.
- Validation summary on submit for forms > 5 fields.

## Motion

`prefers-reduced-motion: reduce` disables all non-essential transitions, disables the stage rail fill animation and switches drawer/modal to instant appearance with focus management intact.

## Screen reader narrative for critical flows

Approval flow reads: "Approval request for Payment Engine V2, advancing production exposure from 1 percent to 10 percent. Expires in 23 hours 40 minutes. Approve button." After decision: "Approved. Stage advancing." After verification: "Verified at 10 percent."

## Testing

| Test | Tool |
| --- | --- |
| Automated rules | axe-core in Vitest (component) and Playwright (page) |
| Keyboard-only walkthrough | manual per milestone |
| Screen reader spot check | NVDA (Windows) or VoiceOver (macOS) on approval + release detail |
| Zoom 200 % | manual |
| Reduced motion | Playwright emulation |

## Dependencies

[frontend-design](frontend-design.md).

## Acceptance criteria

- Zero axe violations of serious/critical severity on all routes.
- Approval and release detail operable with keyboard only.
- Charts provide an accessible alternative.

## Related documents

- [colour-system](colour-system.md)
- [data-visualization-guidelines](data-visualization-guidelines.md)
