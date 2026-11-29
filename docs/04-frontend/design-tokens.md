# Design Tokens

## Purpose

Define the complete token set as the single source for colour, type, space, radius, border, elevation and motion, and how tokens map into Tailwind.

## Scope

`styles/tokens.css` + Tailwind config. Semantics in [colour-system](colour-system.md).

## Naming

`--rm-<category>-<role>[-<modifier>]`. Categories: `bg`, `surface`, `border`, `text`, `accent`, `success`, `warning`, `danger`, `neutral`, `space`, `radius`, `font`, `text-size`, `leading`, `weight`, `dur`, `ease`, `z`.

## Colour tokens (dark, default)

```css
:root {
  --rm-bg-base: #0B0D10;
  --rm-bg-subtle: #101317;
  --rm-surface: #14181D;
  --rm-surface-raised: #1A1F26;
  --rm-surface-inset: #0E1114;

  --rm-border: #242A31;
  --rm-border-strong: #313943;

  --rm-text: #E6E9ED;
  --rm-text-muted: #9AA4B2;
  --rm-text-faint: #6B7480;

  --rm-accent: #4F7CFF;
  --rm-accent-hover: #6A8FFF;
  --rm-accent-subtle: rgba(79,124,255,0.12);

  --rm-success: #3FB950;
  --rm-success-subtle: rgba(63,185,80,0.12);
  --rm-warning: #D29922;
  --rm-warning-subtle: rgba(210,153,34,0.12);
  --rm-danger: #F85149;
  --rm-danger-subtle: rgba(248,81,73,0.12);
  --rm-neutral: #8B949E;
  --rm-neutral-subtle: rgba(139,148,158,0.12);
}
```

## Space, radius, border

| Token | Value |
| --- | --- |
| `--rm-space-0..12` | 0,2,4,8,12,16,20,24,32,40,48,64 |
| `--rm-radius-sm` | 4 |
| `--rm-radius-md` | 8 |
| `--rm-radius-lg` | 12 |
| `--rm-radius-full` | 999 |
| `--rm-border-w` | 1 |

## Typography tokens

| Token | Value |
| --- | --- |
| `--rm-font-ui` | `Inter, ui-sans-serif, system-ui, -apple-system, Segoe UI, sans-serif` |
| `--rm-font-mono` | `"JetBrains Mono", ui-monospace, SFMono-Regular, Menlo, monospace` |
| `--rm-text-display` | 32/38 600 |
| `--rm-text-h1` | 22/28 600 |
| `--rm-text-h2` | 17/24 600 |
| `--rm-text-h3` | 14/20 600 |
| `--rm-text-body` | 13.5/20 400 |
| `--rm-text-small` | 12/16 400 |
| `--rm-text-micro` | 11/14 500 uppercase tracking 0.02em |

## Motion tokens

| Token | Value |
| --- | --- |
| `--rm-dur-fast` | 120ms |
| `--rm-dur-base` | 160ms |
| `--rm-dur-slow` | 200ms |
| `--rm-ease-out` | `cubic-bezier(0.2, 0, 0, 1)` |

## Z-index ladder

| Layer | Value |
| --- | --- |
| content | 0 |
| sticky header | 10 |
| sidebar | 20 |
| drawer | 30 |
| overlay | 40 |
| dialog | 50 |
| popover/tooltip | 60 |
| toast | 70 |
| command palette | 80 |

## Tailwind mapping

```js
theme: {
  extend: {
    colors: {
      bg: { base: 'var(--rm-bg-base)', subtle: 'var(--rm-bg-subtle)' },
      surface: { DEFAULT: 'var(--rm-surface)', raised: 'var(--rm-surface-raised)', inset: 'var(--rm-surface-inset)' },
      border: { DEFAULT: 'var(--rm-border)', strong: 'var(--rm-border-strong)' },
      text: { DEFAULT: 'var(--rm-text)', muted: 'var(--rm-text-muted)', faint: 'var(--rm-text-faint)' },
      accent: 'var(--rm-accent)', success: 'var(--rm-success)', warning: 'var(--rm-warning)',
      danger: 'var(--rm-danger)', neutral: 'var(--rm-neutral)',
    },
    borderRadius: { sm: '4px', md: '8px', lg: '12px' },
    fontFamily: { sans: ['Inter'], mono: ['JetBrains Mono'] },
  }
}
```

## Light theme

Overrides only colours; all other tokens unchanged. Defined in `[data-theme="light"]` block. Dark is the default and the reference for contrast checks.

## Rules

1. No component contains a hex value.
2. New tokens require a design review and an entry here.
3. Semantic names only — no `--rm-blue-500`.
4. Chart palettes derive from status tokens plus two neutral series colours, never a rainbow.

## Dependencies

[colour-system](colour-system.md), [typography](typography.md).

## Acceptance criteria

- `grep -r "#[0-9a-fA-F]\{6\}" src/components` returns nothing.
- Contrast pairs documented in the colour system pass AA.

## Related documents

- [spacing-system](spacing-system.md)
- [layout-system](layout-system.md)
