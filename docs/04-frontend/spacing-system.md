# Spacing System

## Purpose

Define the spatial rhythm so that dense pages remain readable and consistent across screens.

## Scope

Spacing, density modes, padding/margin conventions and vertical rhythm.

## Scale

4 px base: `2, 4, 8, 12, 16, 20, 24, 32, 40, 48, 64`. No arbitrary values; the closest scale step is used.

## Vertical rhythm rules

| Element | Value |
| --- | --- |
| Page top padding | 24 |
| Page header → first section | 24 |
| Section → section | 32 |
| Card → card in a grid | 12 |
| Card title → body | 12 |
| Table header → first row | 0 (borders separate) |
| Form field → field | 16 |
| Field label → input | 6 |
| Button group gap | 8 |
| Footer action bar height | 56, with 16 padding |

## Density modes

| Mode | Row height | Cell padding | Use |
| --- | --- | --- | --- |
| Comfortable (default) | 44 | 10/12 | lists, approvals |
| Compact | 34 | 6/10 | audit logs, timeline, flag inventory |

Density is user-toggled per table type and persisted. Compact must retain 34 px minimum to keep target size acceptable with mouse and acceptable keyboard focus visibility.

## Component internals

| Component | Padding | Radius |
| --- | --- | --- |
| Button sm / md | 8×6 / 12×8 | 6 |
| Input | 10×8 | 6 |
| Badge | 6×2 | 4 |
| Card | 16 (compact 12) | 8 |
| Drawer | 20 header/footer, 20 body | 0 |
| Dialog | 20 | 12 |
| Toast | 12 | 8 |

## Alignment rules

1. Numbers right-aligned; labels left; never centred in tables.
2. Metric cards align values on a baseline across the row (fixed label height).
3. Icon + text pairs use 8 px gaps and optical alignment (icon 16 px in a 20 px box).
4. Forms: label above input; helper text 4 px below; error replaces helper (no jump when possible via min-height).

## Whitespace as grouping

- Use 24/32 px to separate groups; never use borders plus large gaps for the same separation.
- Use 8/12 px inside a group.
- Avoid nesting cards more than one level; use insets and dividers instead.

## Dependencies

[design-tokens](design-tokens.md).

## Acceptance criteria

- Lint forbids arbitrary spacing classes (`p-[13px]`).
- Density toggle persists and keeps alignment.
- Visual regression snapshots cover both modes for tables.

## Related documents

- [layout-system](layout-system.md)
- [frontend-design](frontend-design.md)
