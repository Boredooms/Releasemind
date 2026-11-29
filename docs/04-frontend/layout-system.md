# Layout System

## Purpose

Define the application shell grid, page templates and content width rules.

## Scope

Layout structure. Shell components in [application-shell](application-shell.md).

## Shell dimensions

| Region | Desktop ≥ 1280 | Tablet 768–1279 | Mobile < 768 |
| --- | --- | --- | --- |
| Sidebar | 240 fixed (64 collapsed) | 64 icons, hover expand | off-canvas |
| Topbar | 48 sticky | 48 sticky | 48 sticky |
| Content padding | 24 | 16 | 12 |
| Max content width | 1440 | fluid | fluid |
| Right rail | 320 (8/4 split) | stacked | stacked |

## Page templates

| Template | Grid | Used by |
| --- | --- | --- |
| `T-summary` | 4-up metric row + 2-col content | Command Center, project overview |
| `T-detail` | 8/4 split: content + evidence rail | Release detail, incident detail, decision detail |
| `T-list` | full-width table + filter bar | Releases, approvals, audit, flags |
| `T-form` | 640 max width, single column, sticky footer | Create release, settings, connections |
| `T-split` | 320 list + fluid detail | Approvals queue, incidents, flags |
| `T-full` | single chart/table, no rail | Observatory, Memory |

## Grid rules

- 12 columns, 24 gutter, 8 min row gap.
- Metric cards: `col-span-3` at ≥1280, `col-span-6` at 768–1279, `col-span-12` below.
- Detail rail collapses under content below 1280; it never becomes a fixed right panel on mobile.
- Tables never exceed the content width; horizontal scroll inside a bounded container with sticky first column if > 6 columns.

## Sticky behaviour

| Element | Sticky | Offset |
| --- | --- | --- |
| Topbar | yes | 0 |
| Page header action bar | yes below 80 px scroll | 48 |
| Table header | yes inside scroll container | — |
| Detail action footer | yes (form pages) | bottom 0 |

## Scroll containers

- One scroll owner per view: the main region scrolls; cards do not scroll unless they are tables with fixed height (max 60 vh).
- Nested scroll areas are forbidden except table bodies and code wells.

## Responsive transformations

| Component | Desktop | Mobile |
| --- | --- | --- |
| Stage rail | horizontal with labels | vertical stepper |
| Table | grid table | stacked rows (label/value) |
| Evidence rail | right column | accordion below content |
| Command palette | centred modal | full-screen sheet |
| Filters | inline chips | bottom sheet |

## Dependencies

[frontend-design](frontend-design.md), [responsive-design](responsive-design.md).

## Acceptance criteria

- No horizontal page scroll at 768 px width.
- Layout templates implemented as reusable wrappers, not per-page markup.
- Sticky elements do not overlap focus rings.

## Related documents

- [application-shell](application-shell.md)
- [component-architecture](component-architecture.md)
