import { Link, useParams } from 'react-router-dom'
import { PageHeader } from '@/components/PageHeader'
import { DecisionBadge, SeverityBadge, StatusBadge } from '@/components/status'
import { EmptyState, ErrorState, LoadingState, UnknownState } from '@/components/states'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardBody, CardHeader, CardTitle } from '@/components/ui/card'
import { Table, Td, Th, Tr } from '@/components/ui/table'
import { absoluteTime, humanize, ms, pct } from '@/lib/format'
import { useReleaseChanges } from '@/lib/integration-queries'
import { useIncidents, useRelease, useTimeline } from '@/lib/queries'
import { useReleaseTelemetry, type TelemetryWindow } from '@/lib/telemetry'
import type { Incident, TimelineEntry } from '@/lib/types'
import { CiBadge } from '@/pages/Integrations'
import { SourceBadge } from '@/pages/Observatory'

/** The window whose decision first blocked, if any. Unknown windows are never treated as the cause. */
export function firstBlock(windows: TelemetryWindow[]): TelemetryWindow | undefined {
  return [...windows].sort((a, b) => a.window_start.localeCompare(b.window_start)).find((w) => w.decision === 'block')
}

/** Key moments, in order: start, each verified exposure, approvals, pause, rollback. */
const KEY = /^(release\.(started|paused|resumed|rollback_started|rolled_back|failed|completed)|flagsmith\.state\.verified|approval\.(decided|requested)|verification\.failed|stage\.)/
export function keyMoments(t: TimelineEntry[]): TimelineEntry[] {
  return t.filter((e) => KEY.test(e.action))
}

function exposureOf(e: TimelineEntry): number | null {
  const p = (e.after as { percentage?: number } | null)?.percentage
  return typeof p === 'number' ? p : null
}

export function Autopsy() {
  const { releaseId = '' } = useParams()
  const release = useRelease(releaseId)
  const timeline = useTimeline(releaseId)
  const incidents = useIncidents()
  const telemetry = useReleaseTelemetry(releaseId, 'all')
  const changes = useReleaseChanges(releaseId)
  if (release.isPending) return <LoadingState rows={6} />
  if (release.isError) return <ErrorState error={release.error} onRetry={() => release.refetch()} />
  const r = release.data
  const mine: Incident[] = (incidents.data ?? []).filter((i) => i.release_id === releaseId)
  const windows = telemetry.data?.windows ?? []
  const block = firstBlock(windows)
  const unknownCount = windows.filter((w) => w.unknown || !w.sufficient).length
  const sources = [...new Set(windows.map((w) => w.source))]
  return (
    <>
      <PageHeader
        title={`Autopsy: ${r.name}`}
        eyebrow="Learn"
        description="Assembled from the stored record: decisions, provider read-backs, approvals and linked changes. Nothing here is inferred."
        actions={<><StatusBadge status={r.status} /><Button asChild variant="ghost"><Link to={`/app/releases/${r.id}`}>Open release</Link></Button></>}
      />
      <div className="space-y-4">
        <Card>
          <CardHeader><CardTitle>Summary</CardTitle></CardHeader>
          <CardBody>
            <dl className="grid gap-5 sm:grid-cols-2 lg:grid-cols-5">
              <div><dt className="label-micro">Outcome</dt><dd className="mt-1"><StatusBadge status={r.status} /></dd></div>
              <div><dt className="label-micro">Verified exposure now</dt><dd className="mt-1 tabular">{r.current_percentage == null ? '—' : `${r.current_percentage}%`}</dd></div>
              <div><dt className="label-micro">Started / ended</dt><dd className="mt-1 text-small">{absoluteTime(r.started_at)}<br />{r.completed_at ? absoluteTime(r.completed_at) : 'not ended'}</dd></div>
              <div><dt className="label-micro">Windows evaluated</dt><dd className="mt-1 tabular">{telemetry.isPending ? '…' : `${windows.length} (${unknownCount} unknown)`}</dd></div>
              <div><dt className="label-micro">Evidence source</dt><dd className="mt-1 flex flex-wrap gap-1">{sources.length ? sources.map((s) => <SourceBadge key={s} source={s} />) : <SourceBadge source={null} />}</dd></div>
            </dl>
          </CardBody>
        </Card>

        <Card>
          <CardHeader><CardTitle>What tripped</CardTitle></CardHeader>
          {telemetry.isPending ? <LoadingState rows={2} /> : telemetry.isError ? <ErrorState error={telemetry.error} onRetry={() => telemetry.refetch()} /> : !block ? (
            <UnknownState title="No blocking window">No stored window was blocked by a guardrail for this release.{unknownCount ? ` ${unknownCount} window(s) were unknown; unknown is not healthy and is not a cause.` : ''}</UnknownState>
          ) : (
            <CardBody className="space-y-3">
              <p className="text-body">
                Window {absoluteTime(block.window_start)} → {absoluteTime(block.window_end)} at <span className="tabular">{r.stages.find((s) => s.id === block.stage_id)?.percentage ?? '—'}%</span> exposure, {block.count_total} samples: <DecisionBadge result="block" />
              </p>
              <Table>
                <thead><tr><Th>Check</Th><Th>Observed</Th><Th>Limit</Th><Th>Result</Th></tr></thead>
                <tbody>
                  {(block.checks ?? []).map((c) => (
                    <Tr key={c.name}>
                      <Td>{humanize(c.name)}</Td>
                      <Td className="tabular">{c.observed ?? 'unknown'}</Td>
                      <Td className="tabular text-text-muted">{c.comparator} {c.threshold}</Td>
                      <Td>{c.passed == null ? <DecisionBadge result="unknown" /> : <DecisionBadge result={c.passed ? 'pass' : 'block'} />}</Td>
                    </Tr>
                  ))}
                </tbody>
              </Table>
              <p className="text-small text-text-faint">Payment failure {pct(block.payment_failure_rate, 2)} · error rate {pct(block.error_rate, 2)} · P95 {ms(block.p95_latency_ms)}</p>
            </CardBody>
          )}
        </Card>

        <Card>
          <CardHeader><CardTitle>Incidents</CardTitle></CardHeader>
          {incidents.isPending ? <LoadingState rows={2} /> : mine.length === 0 ? <EmptyState title="No incident for this release" /> : (
            <Table>
              <thead><tr><Th>Incident</Th><Th>Severity</Th><Th>Status</Th><Th>Exposure at trigger</Th><Th>Opened</Th></tr></thead>
              <tbody>{mine.map((i) => (
                <Tr key={i.id}>
                  <Td><Link className="font-medium hover:underline" to={`/app/incidents/${i.id}`}>{i.title}</Link></Td>
                  <Td><SeverityBadge severity={i.severity} /></Td>
                  <Td><Badge>{humanize(i.status)}</Badge></Td>
                  <Td className="tabular">{i.exposure_at_trigger == null ? '—' : `${i.exposure_at_trigger}%`}</Td>
                  <Td className="text-text-muted">{absoluteTime(i.opened_at)}</Td>
                </Tr>
              ))}</tbody>
            </Table>
          )}
        </Card>

        <Card>
          <CardHeader><CardTitle>Sequence</CardTitle></CardHeader>
          {timeline.isPending ? <LoadingState rows={4} /> : timeline.isError ? <ErrorState error={timeline.error} onRetry={() => timeline.refetch()} /> : (
            <Table>
              <thead><tr><Th>When</Th><Th>Event</Th><Th>Actor</Th><Th>Exposure</Th></tr></thead>
              <tbody>{keyMoments(timeline.data).map((e) => (
                <Tr key={e.id}>
                  <Td className="tabular text-text-muted">{absoluteTime(e.occurred_at)}</Td>
                  <Td className="font-mono text-small">{e.action}</Td>
                  <Td className="text-text-muted">{e.actor_label ?? e.actor_type}</Td>
                  <Td className="tabular">{exposureOf(e) == null ? '—' : `${exposureOf(e)}%`}</Td>
                </Tr>
              ))}</tbody>
            </Table>
          )}
        </Card>

        <Card>
          <CardHeader><CardTitle>Linked changes</CardTitle></CardHeader>
          {changes.isPending ? <LoadingState rows={2} /> : !changes.data?.items.length ? <EmptyState title="No linked changes">No pull request was linked, so the change set behind this release is not on record.</EmptyState> : (
            <Table>
              <thead><tr><Th>Change</Th><Th>CI</Th><Th>Diff</Th></tr></thead>
              <tbody>{changes.data.items.map((c) => (
                <Tr key={c.id}>
                  <Td>{c.pr_url ? <a className="hover:underline" href={c.pr_url} target="_blank" rel="noreferrer">#{c.pr_number} {c.title}</a> : c.commit_sha.slice(0, 7)}</Td>
                  <Td><CiBadge status={c.ci_status} /></Td>
                  <Td className="tabular text-small">{c.files_changed ?? '—'} files</Td>
                </Tr>
              ))}</tbody>
            </Table>
          )}
        </Card>
        <p className="text-small text-text-faint">Rollback changes provider configuration only. Payments already captured and other side effects are not reverted.</p>
      </div>
    </>
  )
}
