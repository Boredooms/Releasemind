/**
 * Motion vocabulary. Product UI: critically damped springs and short ease-out (no bounce).
 * Bounce is reserved for momentum gestures. Marketing timelines live in the marketing components.
 */
export const spring = { type: 'spring', bounce: 0, duration: 0.4 } as const
export const springSnappy = { type: 'spring', bounce: 0, duration: 0.28 } as const
export const springMomentum = { type: 'spring', bounce: 0.18, duration: 0.45 } as const
export const easeOut = [0.23, 1, 0.32, 1] as const
export const easeInOut = [0.77, 0, 0.175, 1] as const

/** One list entrance: small, non-uniform stagger, capped so long lists never wait. */
export function stagger(i: number, base = 0.035, cap = 0.3) {
  return Math.min(cap, i * base + (i > 3 ? 0.02 : 0))
}
