import { useState } from 'react'
import { Link, useParams } from 'react-router-dom'
import { toast } from 'sonner'
import { FlaskConical } from 'lucide-react'
import { PageHeader } from '@/components/PageHeader'
import { QueryBoundary } from '@/components/QueryBoundary'
import { DecisionBadge, StatusBadge } from '@/components/status'
import { EmptyState, ErrorState, LoadingState, UnknownState } from '@/components/states'
import { TelemetryChart } from '@/components/TelemetryChart'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { ToggleGroupItem, ToggleGroupRoot } from '@/components/smoothui/toggle-group'
import { Card, CardBody, CardHeader, CardTitle } from '@/components/ui/card'
import { Table, Td, Th, Tr } from '@/components/ui/table'
import { ApiError } from '@/lib/api'
import { ms, pct, relativeTime } from '@/lib/format'
import { useRelease, useReleases } from '@/lib/queries'
import {
  seriesFromWindows, stageLabel, useReleaseHealth, useReleaseTelemetry, useSynthetic, useSystemStatus,
  type Range, type ReleaseHealth, type TelemetryWindow,
} from '@/lib/telemetry'

export function Observatory() {
  const q = useReleases()
  return (
    <>
      <PageHeader title="Observatory" eyebrow="Operate" description="Telemetry evidence per release. Windows without enough data are shown as unknown." />
      <Card>
        <QueryBoundary query={q} empty={<EmptyState title="No releases to observe">Create a release; its telemetry windows appear here once events arrive.</EmptyState>}>
          {(items) => (
            <Table>
              <thead><tr><Th>Release</Th><Th>Status</Th><Th>Verified exposure</Th><Th>Started</Th></tr></thead>
              <tbody>
                {items.map((r) => (
                  <Tr key={r.id}>
                    <Td><Link className="font-medium hover:underline" to={`/app/observatory/${r.id}`}>{r.name}</Link></Td>
                    <Td><StatusBadge status={r.status} /></Td>
                    <Td className="tabular">{r.current_percentage == null ? '—' : `${r.current_percentage}%`}</Td>
                    <Td className="text-text-muted">{r.started_at ? relativeTime(r.started_at) : 'not started'}</Td>
                  </Tr>
                ))}
              </tbody>
            </Table>
          )}
        </QueryBoundary>
      </Card>
    </>
  )
}

/** Labels where the evidence came from. Synthetic is called out loudly so it is never read as production. */
export function SourceBadge({ source }: { source: string | null | undefined }) {
  if (!source) return <Badge tone="unknown">no source</Badge>
  if (source === 'synthetic') return <Badge tone="warning"><FlaskConical className="size-3.5" aria-hidden />synthetic</Badge>
  return <Badge tone="neutral">{source}</Badge>
}

export function HealthPanel({ h }: { h: ReleaseHealth }) {
  const tone = h.health === 'healthy' ? 'success' : h.health === 'critical' ? 'danger' : 'unknown'
  return (
    <Card>
      <CardBody>
        <dl className="grid gap-5 sm:grid-cols-5">
          <div><dt className="label-micro">Health</dt><dd className="mt-1"><Badge tone={tone} data-testid="health">{h.health}</Badge></dd></div>
          <div><dt className="label-micro">Verified exposure</dt><dd className="mt-1 tabular">{h.exposure == null ? '—' : `${h.exposure}%`}</dd></div>
          <div><dt className="label-micro">Checks passed</dt><dd className="mt-1 tabular">{h.checks_total ? `${h.checks_passed}/${h.checks_total}` : '—'}</dd></div>
          <div><dt className="label-micro">Last window</dt><dd className="mt-1">{h.last_window_end ? relativeTime(h.last_window_end) : 'none yet'}{h.stale && <Badge tone="warning" className="ml-2">stale</Badge>}</dd></div>
          <div><dt className="label-micro">Source</dt><dd className="mt-1"><SourceBadge source={h.source} /></dd></div>
        </dl>
        {h.health === 'unknown' && (
          <p className="mt-4 text-small text-text-muted">
            Unknown is not healthy. {h.stale ? 'The last decision is older than two windows.' : h.reason === 'no_decision_yet' ? 'No telemetry window has been evaluated for this stage yet.' : h.reason ? `Reason: ${h.reason.replace(/_/g, ' ')}.` : ''}
          </p>
        )}
      </CardBody>
    </Card>
  )
}

function WindowsTable({ windows, stages }: { windows: TelemetryWindow[]; stages: { id: string; percentage: number }[] }) {
  return (
    <Table>
      <thead>
        <tr><Th>Window</Th><Th>Stage</Th><Th>Samples</Th><Th>Payment failure</Th><Th>Error rate</Th><Th>P95</Th><Th>Decision</Th><Th>Source</Th></tr>
      </thead>
      <tbody>
        {[...windows].reverse().map((w) => (
          <Tr key={`${w.stage_id}-${w.window_start}`} data-unknown={w.unknown || !w.sufficient || undefined}>
            <Td className="tabular text-text-muted">{new Date(w.window_start).toLocaleTimeString('en', { hour: '2-digit', minute: '2-digit' })}–{new Date(w.window_end).toLocaleTimeString('en', { hour: '2-digit', minute: '2-digit' })}</Td>
            <Td className="tabular">{stageLabel(w.stage_id, stages)}</Td>
            <Td className="tabular">{w.count_total}{!w.sufficient && <span className="ml-1 text-small text-text-faint">(insufficient)</span>}</Td>
            <Td className="tabular">{w.sufficient ? pct(w.payment_failure_rate, 2) : 'unknown'}</Td>
            <Td className="tabular">{w.sufficient ? pct(w.error_rate, 2) : 'unknown'}</Td>
            <Td className="tabular">{w.sufficient ? ms(w.p95_latency_ms) : 'unknown'}</Td>
            <Td>{w.decision ? <DecisionBadge result={w.decision} /> : <span className="text-text-faint">not evaluated</span>}{w.reason && <p className="text-small text-text-faint">{w.reason.replace(/_/g, ' ')}</p>}</Td>
            <Td><SourceBadge source={w.source} /></Td>
          </Tr>
        ))}
      </tbody>
    </Table>
  )
}

/** Local environments only: drives the real ingest path with labelled synthetic events. */
function SyntheticControls({ projectId, releaseId }: { projectId: string; releaseId: string }) {
  const sys = useSystemStatus()
  const gen = useSynthetic(projectId)
  if (sys.data?.environment !== 'local') return null
  const run = (profile: 'healthy' | 'regression') =>
    gen.mutate({ release_id: releaseId, profile }, {
      onSuccess: (r) => toast.success(`Sent ${r.accepted} synthetic events (${r.duplicates} duplicates, ${r.rejected} rejected)`),
      onError: (e) => toast.error(e instanceof ApiError ? e.message : 'Could not send synthetic telemetry'),
    })
  return (
    <div className="flex items-center gap-2">
      <Badge tone="warning">local only</Badge>
      <Button size="sm" disabled={gen.isPending} onClick={() => run('healthy')}>Send healthy window</Button>
      <Button size="sm" variant="danger" disabled={gen.isPending} onClick={() => run('regression')}>Send regression window</Button>
    </div>
  )
}

const RANGES: Range[] = ['stage', '30m', '1h', '6h', 'all']

export function ObservatoryDetail() {
  const { releaseId = '' } = useParams()
  const [range, setRange] = useState<Range>('all')
  const release = useRelease(releaseId)
  const tel = useReleaseTelemetry(releaseId, range)
  const health = useReleaseHealth(releaseId)
  if (release.isPending) return <LoadingState rows={5} />
  if (release.isError) return <ErrorState error={release.error} onRetry={() => release.refetch()} />
  const r = release.data
  const th = tel.data?.thresholds
  const ws = tel.data?.window_seconds ?? r.window_seconds
  const windows = tel.data?.windows ?? []
  return (
    <>
      <PageHeader
        title={r.name}
        eyebrow="Observatory"
        description="Each point is one closed telemetry window. Hatched bands are unknown windows, not zero."
        actions={<>{['running', 'awaiting_approval'].includes(r.status) && <SyntheticControls projectId={r.project_id} releaseId={r.id} />}<StatusBadge status={r.status} /></>}
      />
      <div className="space-y-4">
        {health.isPending ? <LoadingState rows={1} /> : health.isError ? <ErrorState error={health.error} onRetry={() => health.refetch()} /> : <HealthPanel h={health.data} />}
        <div className="flex flex-wrap items-center gap-3">
          <ToggleGroupRoot aria-label="Time range" value={[range]} onValueChange={(v: string[]) => v[0] && setRange(v[0] as Range)}>
            {RANGES.map((x) => <ToggleGroupItem key={x} value={x}>{x === 'stage' ? 'Current stage' : x}</ToggleGroupItem>)}
          </ToggleGroupRoot>
          <span className="ml-auto text-small text-text-faint">Window {ws} s · thresholds frozen at release start</span>
        </div>
        {tel.isPending ? <LoadingState rows={4} /> : tel.isError ? <ErrorState error={tel.error} onRetry={() => tel.refetch()} /> : windows.length === 0 ? (
          <Card>
            <UnknownState title="No closed windows yet">
              No telemetry window has closed for this release in this range. Send events with a project API key; a window closes every {ws} s.
            </UnknownState>
          </Card>
        ) : (
          <>
            <div className="grid gap-4 lg:grid-cols-3">
              <Card><CardBody><TelemetryChart title="Payment failure rate" unit="%" points={seriesFromWindows(windows, 'payment_failure_rate', ws)} threshold={th?.max_payment_failure_rate} /></CardBody></Card>
              <Card><CardBody><TelemetryChart title="Error rate" unit="%" points={seriesFromWindows(windows, 'error_rate', ws)} threshold={th?.max_error_rate} /></CardBody></Card>
              <Card><CardBody><TelemetryChart title="P95 latency" unit=" ms" points={seriesFromWindows(windows, 'p95_latency_ms', ws)} threshold={th?.max_p95_latency_ms} /></CardBody></Card>
            </div>
            <Card>
              <CardHeader><CardTitle>Windows and decisions</CardTitle></CardHeader>
              <WindowsTable windows={windows} stages={r.stages} />
            </Card>
          </>
        )}
      </div>
    </>
  )
}
