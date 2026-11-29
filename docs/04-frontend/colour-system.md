# Colour System

## Purpose

Define colour roles, the dark and light palettes, contrast guarantees and the mapping from product state to colour.

## Scope

Colour tokens and their use. Values in [design-tokens](design-tokens.md).

## Structure

Three tiers:

1. **Palette** (raw values, internal only).
2. **Semantic tokens** (`--rm-success`, `--rm-danger`) — the only tokens components may use.
3. **Component tokens** (rare, e.g. `--rm-badge-success-bg` derived from semantic + subtle).

## Semantic mapping

| Product state | Token | Badge | Surface tint |
| --- | --- | --- | --- |
| `healthy`, `pass`, `verified`, `active` | success | green outline | success-subtle |
| `awaiting_approval`, `warning`, `approaching threshold`, `stale` | warning | amber outline | warning-subtle |
| `block`, `failed`, `rolled_back`, `kill_switch`, `critical` | danger | red outline | danger-subtle |
| `unknown`, `insufficient data`, `skipped`, `paused (manual)` | neutral | grey outline | neutral-subtle |
| `applying`, `in progress` | accent | blue outline | accent-subtle |
| Draft / not started | neutral + dashed border | — | none |

Note: `paused` caused by a `BLOCK` uses **danger**, because the cause is a breach. A manual pause uses **neutral**.

## Dark palette (primary)

| Role | Hex | Contrast on `surface` (#14181D) |
| --- | --- | --- |
| bg-base | #0B0D10 | — |
| bg-subtle | #101317 | — |
| surface | #14181D | — |
| surface-raised | #1A1F26 | — |
| surface-inset | #0E1114 | — |
| border | #242A31 | 1.4:1 (non-text, decorative) |
| border-strong | #313943 | 2.1:1 (control outline) |
| text | #E6E9ED | 13.2:1 |
| text-muted | #9AA4B2 | 5.4:1 |
| text-faint | #6B7480 | 3.4:1 — non-essential only |
| accent | #4F7CFF | 4.7:1 |
| success | #3FB950 | 6.6:1 |
| warning | #D29922 | 7.4:1 |
| danger | #F85149 | 4.9:1 |
| neutral | #8B949E | 4.6:1 |

Measurements are indicative; the implementation must verify with a contrast tool and record results in the design review.

## Light palette

| Role | Value | Notes |
| --- | --- | --- |
| bg-base | #F7F8FA | |
| surface | #FFFFFF | |
| surface-raised | #FFFFFF + border-strong | elevation by border, not shadow |
| text | #0E1116 | |
| text-muted | #4A5361 | |
| accent | #2E5BFF | |
| success | #1A7F37 | darker for 4.5:1 on white |
| warning | #9A6700 | |
| danger | #CF222E | |
| neutral | #57606A | |

Charts in light mode use the same semantic hues with 15 % lighter fills to avoid heavy blocks.

## Colour blindness

- Success/danger pairs are also distinguished by icon (check, x) and by position (left status column), not hue alone.
- Chart series: treatment = accent solid, control = neutral dashed; labels always present.
- Never encode more than 3 categories by colour; use shape or label beyond that.

## Chart colour rules

| Series | Colour |
| --- | --- |
| Treatment (V2) | accent |
| Control (V1) | neutral, dashed |
| Threshold | danger, dashed, labelled |
| Band (acceptable range) | success-subtle fill at 8 % |
| Annotations (approval, pause) | warning/danger vertical rule with label |

No gradients in charts. No fill above 12 % opacity.

## Interaction states

| State | Treatment |
| --- | --- |
| Hover (row) | `surface-raised` |
| Focus | 2 px `accent` ring, 2 px offset |
| Selected | `accent-subtle` background + 2 px left accent bar |
| Disabled | `text-faint` + 40 % opacity, no colour change |
| Destructive hover | `danger` background at 12 %, text remains `text` |

## Rules

1. Red is never used for emphasis, only for breach/danger semantics.
2. Green never appears on a non-verified state, including optimistic success.
3. Saturated colour-area limits: never more than ~10 % of a viewport in a status tint.
4. Status is never conveyed by colour alone.

## Dependencies

[design-tokens](design-tokens.md).

## Acceptance criteria

- Contrast audit recorded for both themes.
- Status-to-colour map matches the enum in [project-terminology](../00-governance/project-terminology.md).
- Grayscale screenshot remains interpretable (badges carry text).

## Related documents

- [data-visualization-guidelines](data-visualization-guidelines.md)
- [accessibility](accessibility.md)
