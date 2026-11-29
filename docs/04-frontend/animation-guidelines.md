# Animation Guidelines

## Purpose

Constrain motion to functional transitions so the product feels precise rather than animated.

## Scope

All motion. Tokens in [design-tokens](design-tokens.md).

## Principles

1. Motion explains a change in state, it does not decorate.
2. Duration is short enough to feel instant (< 250 ms) except deliberate progress fills.
3. Nothing loops, pulses or breathes.
4. Reduced motion is fully supported.

## Standard transitions

| Change | Animation | Duration | Easing |
| --- | --- | --- | --- |
| Hover / focus colour | background/colour | 120 ms | ease-out |
| Popover, tooltip | fade + 4 px rise | 160 ms | cubic-bezier(0.2,0,0,1) |
| Dialog | fade + 8 px scale from 0.98 | 160 ms | same |
| Drawer | translateX 100 % → 0 | 200 ms | same |
| Sidebar collapse | width 240 ↔ 64 | 180 ms | same |
| Tab underline | translate X | 160 ms | same |
| Stage rail progress | fill width | 400 ms | ease-out |
| Row insert (new event) | fade in 0 → 1 | 160 ms | linear |
| Toast | slide up 8 px + fade | 160 ms | ease-out |
| Chart series update | opacity crossfade | 200 ms | linear |

## Explicitly banned

- Parallax, scroll-driven animation, sticky-scroll storytelling.
- Number count-up animations.
- Infinite spinners on page level (use skeletons).
- Pulsing status dots (use static colour + text).
- Bounce/spring easing.
- Glow or shimmer beyond skeleton gradient.
- Autoplay video or Lottie.

## Implementation

Motion library, shared variants in `lib/motion.ts`:

```ts
export const fadeRise = { initial: { opacity: 0, y: 4 }, animate: { opacity: 1, y: 0 }, exit: { opacity: 0, y: 4 }, transition: { duration: 0.16, ease: [0.2, 0, 0, 1] } };
export const drawer = { initial: { x: "100%" }, animate: { x: 0 }, exit: { x: "100%" }, transition: { duration: 0.2, ease: [0.2, 0, 0, 1] } };
```

All variants check `useReducedMotion()` and return `{ duration: 0 }`.

## Performance

- Animate only `transform` and `opacity`.
- No layout animation on tables with > 50 rows.
- Charts do not animate on every refetch; only on initial mount and stage change.

## Accessibility

- Reduced motion: instant state changes, no drawer slide, no stage fill animation.
- Motion never conveys information alone (a colour change is always accompanied by text/badge change).

## Dependencies

[design-tokens](design-tokens.md).

## Acceptance criteria

- Every variant respects `prefers-reduced-motion`.
- Visual review confirms no banned pattern.
- No animation exceeds 400 ms.

## Related documents

- [interaction-design](interaction-design.md)
- [accessibility](accessibility.md)
