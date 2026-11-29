import { Link } from 'react-router-dom'
import { motion, useReducedMotion } from 'motion/react'
import { ArrowUpRight } from 'lucide-react'
import { GithubMark } from './GithubMark'
import SmoothButton from '@/components/smoothui/smooth-button'
import InfiniteSlider from '@/components/smoothui/infinite-slider'
import MacTerminal from '@/components/smoothui/mac-terminal'
import BorderBeam from '@/components/smoothui/border-beam'
import GitHubStarsAnimation from '@/components/smoothui/github-stars-animation'
import { MarketingLayout, REPO_URL } from './MarketingLayout'
import { RolloutLadder } from './RolloutLadder'
import { easeOut } from '@/lib/motion'

const PROVIDERS = ['Flagsmith', 'GitHub App', 'PostgreSQL', 'Upstash Redis', 'Clerk', 'Resend', 'Better Stack', 'NVIDIA NIM']

const RULES: [string, string][] = [
  ['Unknown is not healthy', 'A window with too few samples, or none at all, is unknown. It never counts as a pass and never draws as zero.'],
  ['Thresholds freeze at start', 'The policy snapshot is hashed when the release starts. Nobody can loosen it halfway up the ladder.'],
  ['Write, then read back', 'A stage is active only after Flagsmith reports the split it was asked to set. A mismatch pauses the release.'],
  ['Synthetic stays out of production', 'Generated traffic is labelled at ingest and refused as evidence when APP_ENV is production.'],
]

// The audit trail a real release writes (action names as stored), replayed.
const TERMINAL = [
  { id: '1', type: 'output' as const, text: '09:12:04  release.started            Payment Engine V2' },
  { id: '2', type: 'output' as const, text: '09:12:05  stage.applying             split 1 % → payment_v2_canary' },
  { id: '3', type: 'output' as const, text: '09:12:06  flagsmith.state.verified   read back 1 %' },
  { id: '4', type: 'output' as const, text: '09:17:06  decision.pass              1 000 samples · failure 0.8 % · p95 280 ms' },
  { id: '5', type: 'output' as const, text: '09:17:06  approval.requested         1 % → 5 % · expires in 24:00:00' },
  { id: '6', type: 'error' as const, text: '09:23:09  release.paused             failure 2.4 % > 1.5 % at 5 %' },
]

function Hero() {
  const reduce = useReducedMotion()
  const rise = (d: number) => (reduce ? {} : { initial: { opacity: 0, y: 14, filter: 'blur(6px)' }, animate: { opacity: 1, y: 0, filter: 'blur(0px)' }, transition: { duration: 0.7, delay: d, ease: easeOut } })
  return (
    <section className="relative overflow-hidden pt-36 pb-20">
      {/* A single soft light from above: the only decoration on the page. */}
      <div aria-hidden className="pointer-events-none absolute left-1/2 top-[-18rem] h-[36rem] w-[60rem] -translate-x-1/2 rounded-full bg-[radial-gradient(closest-side,oklch(1_0_0/0.09),transparent)]" />
      <div className="relative mx-auto max-w-6xl px-5">
        <motion.a {...rise(0)} href={REPO_URL} target="_blank" rel="noreferrer" className="inline-flex items-center gap-2 rounded-full border border-border bg-[var(--background-subtle)] py-1 pl-1 pr-3 text-sm text-muted-foreground transition-colors hover:text-foreground">
          <span className="rounded-full bg-foreground px-2 py-0.5 text-xs font-medium text-background">Open source</span>
          Read the specification and ADRs <ArrowUpRight className="size-3.5" aria-hidden />
        </motion.a>
        <motion.h1 {...rise(0.06)} className="mt-7 max-w-4xl text-[clamp(2.75rem,7vw,5.5rem)] font-semibold leading-[0.98] tracking-[-0.04em]">
          Ship the feature to one percent. Earn the rest.
        </motion.h1>
        <motion.p {...rise(0.14)} className="mt-6 max-w-xl text-[18px] leading-8 text-muted-foreground">
          ReleaseMind moves a Flagsmith rollout up its ladder only when production telemetry says it may, asks a person before each step, and stops the moment a window regresses.
        </motion.p>
        <motion.div {...rise(0.22)} className="mt-9 flex flex-wrap items-center gap-3">
          <SmoothButton asChild variant="solid" size="lg" shape="pill"><Link to="/register">Start your first release</Link></SmoothButton>
          <SmoothButton asChild variant="outline" size="lg" shape="pill"><Link to="/features">See how it decides</Link></SmoothButton>
        </motion.div>
        <motion.div {...rise(0.32)} className="relative mt-16">
          <BorderBeam duration={9} size={140} className="rounded-2xl">
            <MacTerminal prompt="" lines={TERMINAL} title="audit log · Payment Engine V2" autoPlay loop={false} theme="dark" maxHeight={300} className="w-full" />
          </BorderBeam>
        </motion.div>
      </div>
    </section>
  )
}

function Providers() {
  return (
    <section aria-label="Integrations" className="border-t border-border py-10">
      <p className="mx-auto max-w-6xl px-5 text-sm text-[var(--faint-foreground)]">Talks to the systems you already run</p>
      <div className="mt-5 [mask-image:linear-gradient(90deg,transparent,black_12%,black_88%,transparent)]">
        <InfiniteSlider gap={56} speed={28} speedOnHover={10}>
          {PROVIDERS.map((p) => <span key={p} className="whitespace-nowrap text-lg font-medium text-muted-foreground">{p}</span>)}
        </InfiniteSlider>
      </div>
    </section>
  )
}

function Rules() {
  return (
    <section className="mx-auto max-w-6xl px-5 py-28">
      <h2 className="max-w-2xl text-[clamp(1.875rem,3.5vw,2.75rem)] font-semibold leading-[1.08] tracking-[-0.03em]">Four rules it will not bend, even when you ask nicely.</h2>
      <dl className="mt-14 grid gap-x-12 gap-y-10 md:grid-cols-2">
        {RULES.map(([t, d]) => (
          <div key={t} className="border-t border-border pt-6">
            <dt className="text-lg font-medium tracking-[-0.01em]">{t}</dt>
            <dd className="mt-2 max-w-md text-[15px] leading-7 text-muted-foreground">{d}</dd>
          </div>
        ))}
      </dl>
    </section>
  )
}

function Closing() {
  return (
    <section className="border-t border-border">
      <div className="mx-auto flex max-w-6xl flex-col items-start justify-between gap-8 px-5 py-24 md:flex-row md:items-end">
        <div>
          <h2 className="max-w-xl text-[clamp(1.875rem,3.5vw,2.75rem)] font-semibold leading-[1.08] tracking-[-0.03em]">Connect Flagsmith, map one flag, start at one percent.</h2>
          <p className="mt-4 max-w-md text-muted-foreground">Setup happens in the product: keys are verified live, sealed, and never shown again.</p>
        </div>
        <div className="flex flex-wrap items-center gap-3">
          <SmoothButton asChild variant="solid" size="lg" shape="pill"><Link to="/register">Create an account</Link></SmoothButton>
          <a href={REPO_URL} target="_blank" rel="noreferrer" className="inline-flex h-11 items-center gap-2 rounded-full border border-border px-5 text-sm transition-[background-color,transform] duration-150 hover:bg-[var(--surface)] active:scale-[0.97]">
            <GithubMark />
            <GitHubStarsAnimation owner="Boredooms" repo="Releasemind" showAvatars={false} className="!p-0" />
          </a>
        </div>
      </div>
    </section>
  )
}

export function Landing() {
  return (
    <MarketingLayout>
      <Hero />
      <Providers />
      <RolloutLadder />
      <Rules />
      <Closing />
    </MarketingLayout>
  )
}
