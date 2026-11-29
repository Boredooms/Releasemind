# Responsive Design

## Purpose

Define breakpoints, transformation rules and the supported device floor.

## Scope

All screens. Layout grid in [layout-system](layout-system.md).

## Breakpoints

| Name | Min width | Target |
| --- | --- | --- |
| `sm` | 0 | phone 390–767 |
| `md` | 768 | tablet portrait |
| `lg` | 1024 | tablet landscape / small laptop |
| `xl` | 1280 | primary design target |
| `2xl` | 1440 | wide desktop |

Design is authored at 1440 × 900 and verified at 390, 768, 1024, 1280.

## Supported floor

1280 × 800 is the "full feature" floor for operating a release. Below 1024 the product remains usable for monitoring, approvals review and pausing, but the create-release wizard collapses to one field per step group.

Mobile is **not** a supported surface for kill switch confirmation without an explicit warning that the confirmation requires typing the release name (which remains available).

## Transformations

| Component | ≥1280 | 1024–1279 | 768–1023 | <768 |
| --- | --- | --- | --- | --- |
| Sidebar | 240 | 64 | off-canvas drawer | off-canvas |
| Page header actions | inline + overflow | inline + overflow | primary + overflow | primary full width |
| Stat strip | 4-up | 4-up | 2-up | 1-up |
| Detail split | 8/4 | stacked (rail below) | stacked | stacked |
| Tables | grid | grid, hide 2 secondary cols | priority columns | stacked rows |
| Stage rail | horizontal | horizontal | vertical | vertical stepper |
| Charts | 280 | 240 | 200 | 160, horizontal scroll for dense axes |
| Filters | chips inline | chips inline | "Filters" button + sheet | sheet |
| Dialogs | centred | centred | centred 90vw | full-screen sheet |
| Command palette | centred | centred | 90vw | full-screen |

## Table column priority

Each table declares priorities: 1 = always, 2 = ≥768, 3 = ≥1024, 4 = ≥1280. Example for releases:

| Column | Priority |
| --- | --- |
| Name | 1 |
| Stage / exposure | 1 |
| Status | 1 |
| Health | 2 |
| Updated | 3 |
| Risk | 4 |
| Owner | 4 |

Below 768, each row becomes a card with name, status badge, exposure and a "View" link.

## Touch behaviour

- Minimum target 44 × 44 (mobile), 32 × 32 (desktop).
- Swipe-to-dismiss only for toasts and sheets; never for destructive actions.
- Hover-only affordances must have a tap equivalent.

## Text and overflow

- No horizontal page scroll at any width.
- Long identifiers wrap with `overflow-wrap: anywhere` inside bounded wells.
- Numbers never wrap.

## Testing

| Check | Method |
| --- | --- |
| No horizontal scroll | Playwright viewport sweep |
| Table transformation | snapshot at each breakpoint |
| Touch targets | a11y audit |
| Charts readable | visual review |

## Dependencies

[layout-system](layout-system.md).

## Acceptance criteria

- Screens reviewed at 390, 768, 1024, 1280 with no clipped content.
- Every hover-only interaction has a touch alternative.

## Related documents

- [accessibility](accessibility.md)
- [frontend-testing](frontend-testing.md)
