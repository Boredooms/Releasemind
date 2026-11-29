import { useLayoutEffect, useRef } from 'react'
import { useReducedMotion } from 'motion/react'
import gsap from 'gsap'
import { ScrollTrigger } from 'gsap/ScrollTrigger'

gsap.registerPlugin(ScrollTrigger)

/** Canonical ladder and windows (docs: healthy 0.8 % / 280 ms, regression 2.4 % / 620 ms, limit 1.5 %). */
export const STAGES = [1, 5, 10, 25, 50, 100] as const
const WINDOWS: { stage: number; failure: number; p95: number; result: 'pass' | 'block' }[] = [
  { stage: 1, failure: 0.8, p95: 280, result: 'pass' },
  { stage: 5, failure: 0.8, p95: 280, result: 'pass' },
  { stage: 10, failure: 0.9, p95: 290, result: 'pass' },
  { stage: 25, failure: 2.4, p95: 620, result: 'block' },
]

/**
 * The page's one bold moment. Scrolling scrubs a release up the ladder: each stage needs a passing
 * window, the 25 % window regresses and the gate holds exposure. Static and complete without JS.
 */
export function RolloutLadder() {
  const root = useRef<HTMLDivElement>(null)
  const reduce = useReducedMotion()
  useLayoutEffect(() => {
    if (reduce || !root.current) return
    const ctx = gsap.context(() => {
      const tl = gsap.timeline({
        defaults: { ease: 'power3.out' },
        scrollTrigger: { trigger: root.current, start: 'top top', end: '+=1600', scrub: 0.6, pin: true },
      })
      tl.set('[data-fill]', { scaleX: 0 })
      tl.set('[data-window]', { opacity: 0.25, y: 8 })
      tl.set('[data-gate="block"]', { opacity: 0.25 })
      WINDOWS.forEach((w, i) => {
        tl.to('[data-fill]', { scaleX: w.stage / 100, duration: 1 }, i * 1.2)
        tl.to(`[data-window="${i}"]`, { opacity: 1, y: 0, duration: 0.6 }, i * 1.2 + 0.4)
        tl.to(`[data-stage="${w.stage}"]`, { color: 'var(--foreground)', duration: 0.3 }, i * 1.2 + 0.3)
      })
      tl.to('[data-gate="block"]', { opacity: 1, duration: 0.5 }, WINDOWS.length * 1.2)
      tl.to('[data-fill]', { backgroundColor: 'var(--destructive)', duration: 0.4 }, WINDOWS.length * 1.2)
    }, root)
    return () => ctx.revert()
  }, [reduce])

  return (
    <section ref={root} aria-label="How a release moves" className="relative flex min-h-screen items-center border-y border-border bg-background">
      <div className="mx-auto w-full max-w-6xl px-5 py-24">
        <div className="grid gap-12 lg:grid-cols-[0.9fr_1.1fr] lg:items-center">
          <div>
            <h2 className="text-[clamp(2rem,4vw,3.25rem)] font-semibold leading-[1.05] tracking-[-0.035em]">Exposure climbs only as fast as the evidence.</h2>
            <p className="mt-5 max-w-md text-[17px] leading-7 text-muted-foreground">
              Every stage waits for a closed telemetry window that passes its frozen thresholds, then a verified read-back from Flagsmith. The window that regresses stops the ladder where it is.
            </p>
          </div>
          <div className="rounded-2xl border border-border bg-[var(--background-subtle)] p-6 sm:p-8">
            <div className="flex items-baseline justify-between">
              <span className="text-sm text-muted-foreground">Payment Engine V2</span>
              <span className="font-mono text-xs text-[var(--faint-foreground)]">payment_v2_canary</span>
            </div>
            <div className="relative mt-6 h-3 overflow-hidden rounded-full bg-[var(--surface-raised)]">
              <div data-fill className="absolute inset-y-0 left-0 w-full origin-left rounded-full bg-foreground" style={{ transform: 'scaleX(0.25)' }} />
            </div>
            <ol className="mt-3 grid grid-cols-6 font-mono text-xs text-[var(--faint-foreground)]">
              {STAGES.map((s) => <li key={s} data-stage={s} className="tabular">{s}%</li>)}
            </ol>
            <ul className="mt-8 space-y-2">
              {WINDOWS.map((w, i) => (
                <li key={w.stage} data-window={i} className="grid grid-cols-[3.5rem_1fr_auto] items-center gap-4 rounded-lg border border-border bg-background px-4 py-3">
                  <span className="font-mono text-sm tabular">{w.stage}%</span>
                  <span className="font-mono text-xs text-muted-foreground tabular">failure {w.failure.toFixed(1)} % · p95 {w.p95} ms · 1 000 samples</span>
                  <span data-gate={w.result} className={w.result === 'pass' ? 'rounded-full border border-[color-mix(in_oklab,var(--success)_40%,transparent)] px-2 py-0.5 text-xs text-[var(--success)]' : 'rounded-full border border-[color-mix(in_oklab,var(--destructive)_50%,transparent)] px-2 py-0.5 text-xs text-[var(--destructive)]'}>
                    {w.result === 'pass' ? 'pass' : 'blocked at 1.5 %'}
                  </span>
                </li>
              ))}
            </ul>
            <p className="mt-6 text-sm text-muted-foreground">Paused at 25 % verified exposure. An incident opens; rollback writes 10 %, the last stage that passed, and reads it back.</p>
          </div>
        </div>
      </div>
    </section>
  )
}
