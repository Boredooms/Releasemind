import { Link, useParams, useSearchParams } from 'react-router-dom'
import { PageHeader } from '@/components/PageHeader'
import { QueryBoundary } from '@/components/QueryBoundary'
import { StatusBadge } from '@/components/status'
import { EmptyState, ErrorState, LoadingState, NotConnected, UnknownState } from '@/components/states'
import { TelemetryChart, type WindowPoint } from '@/components/TelemetryChart'
import { Badge } from '@/components/ui/badge'
import { Card, CardBody, CardHeader, CardTitle } from '@/components/ui/card'
import { Table, Td, Th, Tr } from '@/components/ui/table'
import { relativeTime } from '@/lib/format'
import { useDecisions, useRelease, useReleases } from '@/lib/queries'
import type { Decision } from '@/lib/types'

export function Observatory() {
  const q = useReleases()
  return (
    <>
      <PageHeader title="Observatory" eyebrow="Operate" description="Telemetry evidence per release. Windows without enough data are shown as unknown." />
      <Card>
        <QueryBoundary query={q} empty={<EmptyState title="No releases to observe" />}>
          {(items) => (
            <Table>
              <thead><tr><Th>Release</Th><Th>Status</Th><Th>Verified exposure</Th><Th>Started</Th></tr></thead>
              <tbody>
                {items.map((r) => (
                  <Tr key={r.id}>
                    <Td><Link className="font-medium hover:underline" to={`/app/observatory/${r.id}`}>{r.name}</Link></Td>
                    <Td><StatusBadge status={r.status} /></Td>
                    <Td className="tabular">{r.current_percentage == null ? '—' : `${r.current_percentage}%`}</Td>
                    <Td className="text-text-muted">{relativeTime(r.started_at)}</Td>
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

/** Observed value of one named check in each stored decision, oldest first. Missing is null (unknown). */
export function seriesFromDecisions(decisions: Decision[], check: string): WindowPoint[] {
  return [...decisions]
    .sort((a, b) => a.window_end.localeCompare(b.window_end))
    .map((d) => {
      const c = d.checks.find((x) => x.name === check)
      const known = d.result !== 'unknown' && c?.observed != null
      return {
        t: new Date(d.window_end).toLocaleTimeString('en', { hour: '2-digit', minute: '2-digit' }),
        value: known ? (c!.observed as number) : null,
        sufficient: d.sufficient,
      }
    })
}

// Canonical fixture windows (docs/00-governance: healthy 0.8 % / 280 ms, regression 2.4 % / 620 ms, unknown gap).
const FIXTURE_FAILURE: WindowPoint[] = [
  { t: '10:00', value: 0.8 }, { t: '10:05', value: 0.8 }, { t: '10:10', value: null }, { t: '10:15', value: 2.4 }, { t: '10:20', value: 2.4 },
]
const FIXTURE_P95: WindowPoint[] = [
  { t: '10:00', value: 280 }, { t: '10:05', value: 280 }, { t: '10:10', value: null }, { t: '10:15', value: 620 }, { t: '10:20', value: 620 },
]

export function ObservatoryDetail() {
  const { releaseId = '' } = useParams()
  const [params] = useSearchParams()
  const release = useRelease(releaseId)
  const decisions = useDecisions()
  const fixture = import.meta.env.DEV && params.get('fixture') === '1'

  if (release.isPending || decisions.isPending) return <LoadingState rows={5} />
  if (release.isError) return <ErrorState error={release.error} onRetry={() => release.refetch()} />
  if (decisions.isError) return <ErrorState error={decisions.error} onRetry={() => decisions.refetch()} />

  const mine = decisions.data.filter((d) => d.release_id === releaseId)
  const failure = fixture ? FIXTURE_FAILURE : seriesFromDecisions(mine, 'payment_failure_rate')
  const p95 = fixture ? FIXTURE_P95 : seriesFromDecisions(mine, 'p95_latency')
  const limitFailure = Number(release.data.policy_snapshot.max_payment_failure_rate)
  const limitP95 = Number(release.data.policy_snapshot.max_p95_latency_ms)

  return (
    <>
      <PageHeader
        title={release.data.name}
        eyebrow="Observatory"
        description="Each point is one closed telemetry window. Hatched bands are unknown windows, not zero."
        actions={fixture ? <Badge tone="warning">Fixture data, development only</Badge> : <StatusBadge status={release.data.status} />}
      />
      {failure.length === 0 ? (
        <Card>
          <UnknownState title="No closed windows yet">
            This release has no evaluated telemetry window. Ingest and window aggregation arrive with the telemetry engine.
          </UnknownState>
        </Card>
      ) : (
        <div className="grid gap-4 lg:grid-cols-2">
          <Card><CardBody><TelemetryChart title="Payment failure rate" unit="%" points={failure} threshold={limitFailure} /></CardBody></Card>
          <Card><CardBody><TelemetryChart title="P95 latency" unit=" ms" points={p95} threshold={limitP95} /></CardBody></Card>
        </div>
      )}
      <Card className="mt-4">
        <CardHeader><CardTitle>Raw event stream</CardTitle></CardHeader>
        <NotConnected capability="Event explorer" milestone="M4" endpoint="GET /api/v1/releases/{id}/telemetry" />
      </Card>
    </>
  )
}
