import { Link } from 'react-router-dom'
import { motion, useReducedMotion } from 'motion/react'
import { ArrowRight, Plus } from 'lucide-react'
import { PageHeader } from '@/components/PageHeader'
import { QueryBoundary } from '@/components/QueryBoundary'
import { Countdown } from '@/components/Countdown'
import { StatusBadge } from '@/components/status'
import { EmptyState, ErrorState } from '@/components/states'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardHeader, CardTitle } from '@/components/ui/card'
import { Skeleton } from '@/components/ui/skeleton'
import { Table, Td, Th, Tr } from '@/components/ui/table'
import { useApprovals, useDashboard, useMe, useReleases } from '@/lib/queries'
import { useReleaseHealth, useSystemStatus } from '@/lib/telemetry'
import { relativeTime } from '@/lib/format'
import { stagger, easeOut } from '@/lib/motion'
import type { ReleaseSummary } from '@/lib/types'
import { Onboarding } from '@/pages/Organizations'

const OPEN = ['running', 'awaiting_approval', 'paused', 'rolling_back', 'analyzing', 'ready', 'draft']
const LADDER = [1, 5, 10, 25, 50, 100]

/** Share of the ladder reached, aligned with the evenly spaced stage labels (1 % fills one sixth). */
export function ladderFill(value: number | null): number {
  if (value == null || value <= 0) return 0
  const i = LADDER.findIndex((s) => value <= s)
  if (i === -1) return 1
  const lo = i === 0 ? 0 : LADDER[i - 1]
  const within = (value - lo) / (LADDER[i] - lo)
  return (i + within) / LADDER.length
}

/** Verified exposure on the canonical ladder. Width is transform-driven, so it never reflows the row. */
export function ExposureLadder({ value }: { value: number | null }) {
  const reduce = useReducedMotion()
  const v = value ?? 0
  return (
    <div className="w-full">
      <div className="relative h-1.5 overflow-hidden rounded-full bg-[var(--surface-raised)]">
        <motion.div
          className="absolute inset-y-0 left-0 w-full origin-left rounded-full bg-foreground"
          initial={reduce ? false : { scaleX: 0 }}
          animate={{ scaleX: ladderFill(value) }}
          transition={{ duration: 0.6, ease: easeOut }}
        />
      </div>
      <div className="mt-1.5 grid grid-cols-6 text-right font-mono text-[10px] text-text-faint">
        {LADDER.map((s) => <span key={s} className={s <= v && value != null ? 'text-muted-foreground' : undefined}>{s}</span>)}
      </div>
    </div>
  )
}

function HealthPill({ id }: { id: string }) {
  const h = useReleaseHealth(id)
  if (h.isPending) return <Skeleton className="h-5 w-16 rounded-full" />
  if (h.isError) return <Badge tone="unknown">health unavailable</Badge>
  const tone = h.data.health === 'healthy' ? 'success' : h.data.health === 'critical' ? 'danger' : 'unknown'
  const label = h.data.health === 'unknown' && h.data.reason === 'no_decision_yet' ? 'no decision yet' : h.data.health
  return <Badge tone={tone}>{label}{h.data.stale ? ' · stale' : ''}</Badge>
}

function InFlight({ releases }: { releases: ReleaseSummary[] }) {
  const reduce = useReducedMotion()
  const open = releases.filter((r) => OPEN.includes(r.status)).slice(0, 5)
  if (open.length === 0) {
    return (
      <EmptyState title="Nothing in flight" action={<Button asChild variant="primary"><Link to="/app/releases/new">Start a release</Link></Button>}>
        A release links a Flagsmith feature to a staged rollout and the evidence that gates each stage.
      </EmptyState>
    )
  }
  return (
    <ul className="divide-y divide-border">
      {open.map((r, i) => (
        <motion.li
          key={r.id}
          initial={reduce ? false : { opacity: 0, y: 6 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.25, delay: stagger(i), ease: easeOut }}
        >
          <Link to={`/app/releases/${r.id}`} className="group grid items-center gap-x-6 gap-y-3 px-5 py-4 transition-colors duration-150 hover:bg-[oklch(1_0_0/0.025)] md:grid-cols-[minmax(0,1.2fr)_minmax(0,1fr)_auto]">
            <div className="min-w-0">
              <p className="truncate font-medium text-foreground">{r.name}</p>
              <p className="mt-0.5 flex items-center gap-2 text-small text-text-faint">
                <span>{r.environment}</span>
                <span aria-hidden>·</span>
                <span>{r.started_at ? `started ${relativeTime(r.started_at)}` : `created ${relativeTime(r.created_at)}`}</span>
              </p>
            </div>
            <ExposureLadder value={r.current_percentage} />
            <div className="flex items-center gap-2 md:justify-end">
              <StatusBadge status={r.status} />
              {['running', 'awaiting_approval', 'paused'].includes(r.status) && <HealthPill id={r.id} />}
              <ArrowRight className="size-4 text-text-faint transition-transform duration-150 group-hover:translate-x-0.5" aria-hidden />
            </div>
          </Link>
        </motion.li>
      ))}
    </ul>
  )
}

function WaitingOnYou() {
  const q = useApprovals()
  const pending = (q.data ?? []).filter((a) => a.status === 'pending')
  return (
    <Card>
      <CardHeader>
        <CardTitle>Waiting on you</CardTitle>
        <Button asChild variant="ghost" size="sm"><Link to="/app/approvals">Approvals <ArrowRight className="size-3.5" aria-hidden /></Link></Button>
      </CardHeader>
      {q.isPending ? (
        <div className="space-y-2 p-5"><Skeleton className="h-12 w-full" /><Skeleton className="h-12 w-full" /></div>
      ) : q.isError ? (
        <ErrorState error={q.error} onRetry={() => q.refetch()} />
      ) : pending.length === 0 ? (
        <p className="px-5 py-6 text-body text-muted-foreground">No approvals are waiting. A stage that passes its window will appear here with its deadline.</p>
      ) : (
        <ul className="divide-y divide-border">
          {pending.slice(0, 4).map((a) => (
            <li key={a.id} className="flex flex-wrap items-center justify-between gap-4 px-5 py-3.5">
              <div className="min-w-0">
                <p className="truncate font-medium">{a.release_name}</p>
                <p className="mt-0.5 font-mono text-small text-muted-foreground tabular">{a.from_percentage}% → {a.to_percentage}%</p>
              </div>
              <div className="flex items-center gap-4">
                <Countdown requestedAt={a.requested_at} expiresAt={a.expires_at} />
                <Button asChild variant="primary" size="sm"><Link to={`/app/approvals/${a.id}`}>Review</Link></Button>
              </div>
            </li>
          ))}
        </ul>
      )}
    </Card>
  )
}

function Signals() {
  const dash = useDashboard()
  const sys = useSystemStatus()
  const d = dash.data
  const rows: [string, number | undefined, string][] = [
    ['Open incidents', d?.open_incidents, '/app/incidents'],
    ['Blocked windows, 24 h', d?.blocked_decisions_24h, '/app/decisions'],
    ['Unknown windows, 24 h', d?.unknown_decisions_24h, '/app/decisions'],
    ['Projects', d?.projects, '/app/projects'],
  ]
  return (
    <Card>
      <CardHeader><CardTitle>Signals</CardTitle></CardHeader>
      {dash.isError ? <ErrorState error={dash.error} onRetry={() => dash.refetch()} /> : (
        <dl className="divide-y divide-border">
          {rows.map(([label, v, to]) => (
            <Link key={label} to={to} className="flex items-center justify-between px-5 py-3 transition-colors duration-150 hover:bg-[oklch(1_0_0/0.025)]">
              <dt className="text-body text-muted-foreground">{label}</dt>
              <dd className="font-mono text-body tabular">{dash.isPending ? <Skeleton className="h-4 w-6" /> : v ?? '—'}</dd>
            </Link>
          ))}
        </dl>
      )}
      <Link to="/app/system" className="flex items-center justify-between border-t border-border px-5 py-3 text-body transition-colors duration-150 hover:bg-[oklch(1_0_0/0.025)]">
        <span className="text-muted-foreground">System</span>
        {sys.isPending ? <Skeleton className="h-5 w-14 rounded-full" /> : sys.isError ? <Badge tone="unknown">unavailable</Badge> : (
          <Badge tone={sys.data.status === 'ok' ? 'success' : sys.data.status === 'degraded' ? 'warning' : 'danger'}>{sys.data.status}</Badge>
        )}
      </Link>
    </Card>
  )
}

export function CommandCenter() {
  const me = useMe()
  const releases = useReleases()
  if (me.isPending) return <PageHeader title="Command Center" description="Loading your workspace." />
  if (me.isError) return <ErrorState error={me.error} onRetry={() => me.refetch()} />
  if (me.data.organizations.length === 0) return <Onboarding />
  const first = me.data.user.name?.split(' ')[0]
  return (
    <>
      <PageHeader
        title={first ? `Good to see you, ${first}` : 'Command Center'}
        description="What needs a decision right now, and what is exposed to users. Exposure is always the last verified value."
        actions={<Button asChild variant="primary"><Link to="/app/releases/new"><Plus className="size-4" aria-hidden /> New release</Link></Button>}
      />
      <div className="grid gap-5 xl:grid-cols-[minmax(0,1fr)_320px]">
        <div className="space-y-5">
          <WaitingOnYou />
          <Card>
            <CardHeader>
              <CardTitle>In flight</CardTitle>
              <Button asChild variant="ghost" size="sm"><Link to="/app/releases">All releases <ArrowRight className="size-3.5" aria-hidden /></Link></Button>
            </CardHeader>
            <QueryBoundary query={releases} rows={3} isEmpty={() => false}>
              {(items) => <InFlight releases={items} />}
            </QueryBoundary>
          </Card>
          <Card>
            <CardHeader><CardTitle>Recently finished</CardTitle></CardHeader>
            <QueryBoundary query={releases} rows={3} isEmpty={(d) => !d.some((r) => !OPEN.includes(r.status))} empty={<p className="px-5 py-6 text-body text-muted-foreground">Completed, rolled back and cancelled releases appear here.</p>}>
              {(items) => (
                <Table>
                  <thead><tr><Th>Release</Th><Th>Outcome</Th><Th>Final exposure</Th><Th>Ended</Th></tr></thead>
                  <tbody>
                    {items.filter((r) => !OPEN.includes(r.status)).slice(0, 6).map((r) => (
                      <Tr key={r.id}>
                        <Td><Link to={`/app/releases/${r.id}`} className="font-medium hover:underline">{r.name}</Link></Td>
                        <Td><StatusBadge status={r.status} /></Td>
                        <Td className="font-mono tabular">{r.current_percentage == null ? '—' : `${r.current_percentage}%`}</Td>
                        <Td className="text-muted-foreground">{relativeTime(r.completed_at ?? r.created_at)}</Td>
                      </Tr>
                    ))}
                  </tbody>
                </Table>
              )}
            </QueryBoundary>
          </Card>
        </div>
        <aside className="space-y-5"><Signals /></aside>
      </div>
    </>
  )
}
