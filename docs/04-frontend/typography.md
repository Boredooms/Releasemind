# Typography

## Purpose

Specify font choices, scale, numeral handling and text rules for dense engineering data.

## Scope

All UI text. Scale summary in [design-tokens](design-tokens.md).

## Fonts

| Role | Family | Fallback | Loading |
| --- | --- | --- | --- |
| UI | Inter (variable) | system-ui, -apple-system, Segoe UI | self-hosted woff2, `font-display: swap`, preload one weight range |
| Numeric/mono | JetBrains Mono | ui-monospace, Menlo | self-hosted, used sparingly to limit payload |

Both are open-source; no provider dependency or tracking. Total font payload budget: 90 KB (subset latin).

## Scale in use

| Element | Token | Notes |
| --- | --- | --- |
| App title / hero metric | `display` | max once per page |
| Page title | `h1` | one per route |
| Section | `h2` | card group heading |
| Card title | `h3` | with optional badge |
| Body | `body` | default |
| Table meta | `small` | timestamps, secondary lines |
| Table header, field label | `micro` | uppercase, letterspaced |
| Metric value | `mono-num` | tabular figures |

## Numerals

- Always `font-variant-numeric: tabular-nums` in tables, metrics, timelines.
- Percentages: exposure integer (`10%`), rates one decimal (`0.8%`).
- Latency: integer ms below 10 000; `12.4s` above.
- Durations: `4m 12s`, `1h 03m`.
- Dates: absolute in header (`28 Nov 2026, 12:04 UTC`), relative in lists.
- Counts ≥ 1 000: thin-space grouping (`1 000`, `24 500`), never commas inside code/mono contexts.

## Line length and wrapping

- Body copy max 78 characters in prose panels.
- Table cells single-line with truncation + tooltip beyond 48 characters.
- Log/identifier lines never wrap: horizontal scroll within a bounded well.

## Weight usage

| Weight | Use |
| --- | --- |
| 400 | body, table values |
| 500 | micro labels, mono numerals, emphasis inside body |
| 600 | headings, buttons, badges |

Never 700+; heavy weights read as marketing.

## Hierarchy rules

1. One `h1` per page; no skipped heading levels.
2. Section titles are 17 px, not 22 — hierarchy comes from spacing and colour first.
3. Colour changes precede size changes for de-emphasis.
4. Timestamps are `small` + `text-faint`, never bold.

## Accessibility

- Minimum 11 px for micro labels only, never for content.
- Contrast: `text` on `surface` ≈ 13:1; `text-muted` on `surface` ≈ 5.4:1; `text-faint` reserved for non-essential (timestamps in lists) at ≥ 4.5:1 on `surface`.
- Text resizes to 200 % without loss of content (no fixed-height text containers).
- Letter-spacing on uppercase micro labels improves legibility of 11 px text.

## Dependencies

[design-tokens](design-tokens.md).

## Acceptance criteria

- Font payload ≤ 90 KB; no render-blocking font request.
- Snapshot tests assert scale usage per component.
- 200 % zoom review passes with no clipped metrics.

## Related documents

- [colour-system](colour-system.md)
- [accessibility](accessibility.md)
