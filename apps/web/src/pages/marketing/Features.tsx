import { Link } from 'react-router-dom'
import SmoothButton from '@/components/smoothui/smooth-button'
import CodeBlock from '@/components/smoothui/code-block'
import { AccordionHeader, AccordionItem, AccordionPanel, AccordionRoot, AccordionTrigger } from '@/components/smoothui/accordion'
import { MarketingLayout } from './MarketingLayout'

const INGEST = `curl -X POST https://telemetry.example.com/api/v1/telemetry/events \\
  -H "Authorization: Bearer $RELEASEMIND_PROJECT_KEY" \\
  -H "Content-Type: application/json" \\
  -d '{
    "event_id": "8f1c2a7e-4f0b-4c1e-9d55-2a6b0f3e9c41",
    "event_type": "payment.completed",
    "release_id": "01a2281a-9377-7196-ba25-2dae5de4b7d5",
    "identity_id": "user_4821",
    "variant": "treatment",
    "latency_ms": 280,
    "success": true,
    "occurred_at": "2026-11-29T10:04:12Z"
  }'`

const SECTIONS: { id: string; title: string; body: string; facts: [string, string][] }[] = [
  {
    id: 'ladder',
    title: 'A rollout ladder with gates',
    body: 'Stages default to 1, 5, 10, 25, 50 and 100 percent. One stage is active at a time and one release is open per project. A stage becomes active only after Flagsmith reports back the split it was asked to set.',
    facts: [['Stages', '1 → 5 → 10 → 25 → 50 → 100 %'], ['Read-back', 'required before a stage is active'], ['Rollback', 'to the last verified stage']],
  },
  {
    id: 'evidence',
    title: 'Evidence windows, not dashboards',
    body: 'Events arrive with a project key and are attributed to the release and stage. Each 300 second window is evaluated against thresholds frozen at start. Fewer than 100 samples is unknown, and unknown never passes.',
    facts: [['Payment failure', '≤ 1.5 %'], ['Error rate', '≤ 2.0 %'], ['P95 latency', '≤ 500 ms'], ['Minimum samples', '100 per window']],
  },
  {
    id: 'people',
    title: 'People approve, the system verifies',
    body: 'A passing window opens an approval with a 24 hour TTL. Approvers are emailed through Resend and can see delivery per recipient. The person who requested an advance cannot approve it unless the organisation allows it.',
    facts: [['Approval TTL', '86 400 s'], ['Self-approval', 'off by default'], ['Notifications', 'sent, then delivery tracked']],
  },
  {
    id: 'changes',
    title: 'What changed, attached to the release',
    body: 'The GitHub App delivers signed webhooks. Pull requests, check runs and workflow results attach to the open release for the mapped repository, so a regression comes with its change set.',
    facts: [['Webhooks', 'HMAC-SHA256, replay-safe'], ['Tokens', 'installation tokens, never stored'], ['Repository', 'set per project in the UI']],
  },
]

const FAQ: [string, string][] = [
  ['Does ReleaseMind evaluate feature flags?', 'No. Flagsmith owns flag state and targeting. ReleaseMind changes the segment split for a release and reads it back; your services keep evaluating flags through Flagsmith.'],
  ['What happens when telemetry stops arriving?', 'The window closes with too few samples and the decision is unknown. Health shows unknown, not healthy, and no advance is offered.'],
  ['Can AI approve a rollout?', 'No. AI summaries are advisory, labelled, and metered. Only a person with approval rights can approve a stage advance.'],
  ['Can I loosen a threshold during a release?', 'No. The policy is snapshotted and hashed at start. Change it for the next release.'],
]

export function Features() {
  return (
    <MarketingLayout>
      <section className="mx-auto max-w-6xl px-5 pt-36 pb-16">
        <h1 className="max-w-3xl text-[clamp(2.5rem,5.5vw,4.25rem)] font-semibold leading-[1.02] tracking-[-0.04em]">How ReleaseMind decides when a flag may move.</h1>
        <p className="mt-6 max-w-xl text-[17px] leading-8 text-muted-foreground">Four parts, each with a rule you can check in the audit log afterwards.</p>
      </section>

      <div className="mx-auto grid max-w-6xl gap-12 px-5 pb-24 lg:grid-cols-[13rem_1fr]">
        <nav aria-label="On this page" className="hidden lg:block">
          <ol className="sticky top-28 space-y-1 border-l border-border">
            {SECTIONS.map((s, i) => (
              <li key={s.id}>
                <a href={`#${s.id}`} className="-ml-px block border-l border-transparent py-1.5 pl-4 text-sm text-muted-foreground transition-colors hover:border-foreground hover:text-foreground">
                  <span className="mr-2 font-mono text-xs text-[var(--faint-foreground)]">{i + 1}</span>{s.title}
                </a>
              </li>
            ))}
          </ol>
        </nav>
        <div className="space-y-24">
          {SECTIONS.map((s) => (
            <section key={s.id} id={s.id} className="scroll-mt-28">
              <h2 className="text-[clamp(1.5rem,2.6vw,2rem)] font-semibold tracking-[-0.025em]">{s.title}</h2>
              <p className="mt-4 max-w-2xl text-[16px] leading-7 text-muted-foreground">{s.body}</p>
              <dl className="mt-8 grid overflow-hidden rounded-xl border border-border sm:grid-cols-2">
                {s.facts.map(([k, v]) => (
                  <div key={k} className="border-b border-border bg-[var(--background-subtle)] px-5 py-4 last:border-b-0 sm:odd:border-r">
                    <dt className="text-sm text-muted-foreground">{k}</dt>
                    <dd className="mt-1 font-mono text-sm tabular">{v}</dd>
                  </div>
                ))}
              </dl>
              {s.id === 'evidence' && (
                <div className="mt-8">
                  <CodeBlock code={INGEST} language="bash" filename="send one event" copyable showLineNumbers={false} />
                </div>
              )}
            </section>
          ))}
        </div>
      </div>

      <section className="border-t border-border">
        <div className="mx-auto grid max-w-6xl gap-10 px-5 py-24 lg:grid-cols-[0.8fr_1.2fr]">
          <h2 className="text-[clamp(1.75rem,3vw,2.5rem)] font-semibold leading-[1.1] tracking-[-0.03em]">Questions people ask before the first release</h2>
          <AccordionRoot>
            {FAQ.map(([q, a]) => (
              <AccordionItem key={q} value={q}>
                <AccordionHeader><AccordionTrigger>{q}</AccordionTrigger></AccordionHeader>
                <AccordionPanel><p className="pb-4 text-muted-foreground">{a}</p></AccordionPanel>
              </AccordionItem>
            ))}
          </AccordionRoot>
        </div>
        <div className="mx-auto max-w-6xl px-5 pb-24">
          <SmoothButton asChild variant="solid" size="lg" shape="pill"><Link to="/register">Create an account</Link></SmoothButton>
        </div>
      </section>
    </MarketingLayout>
  )
}
