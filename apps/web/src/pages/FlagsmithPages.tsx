import { Link, useParams } from 'react-router-dom'
import { ArrowRight, Flag, Layers } from 'lucide-react'
import { PageHeader } from '@/components/PageHeader'
import { ProjectSelect, useProjectChoice } from '@/components/ProjectPicker'
import { QueryBoundary } from '@/components/QueryBoundary'
import { StageRail } from '@/components/StageRail'
import { StatusBadge } from '@/components/status'
import { EmptyState, ErrorState, LoadingState } from '@/components/states'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardBody, CardHeader, CardTitle } from '@/components/ui/card'
import { Table, Td, Th, Tr } from '@/components/ui/table'
import { useFlagsmithStatus, useInventory, type Inventory } from '@/lib/integration-queries'
import { useRelease, useReleases } from '@/lib/queries'
import { relativeTime } from '@/lib/format'
import { ExposureLadder } from '@/pages/CommandCenter'

/** Every Flagsmith screen reads the live inventory of the selected project's connection. */
function useLiveInventory() {
  const { projects, project, choose } = useProjectChoice()
  const status = useFlagsmithStatus(project?.id ?? null)
  const inventory = useInventory(project?.id ?? null, !!status.data?.connected)
  return { projects, project, choose, status, inventory }
}

function Frame({ title, description, children }: { title: string; description: string; children: (inv: Inventory, projectId: string) => React.ReactNode }) {
  const { projects, project, choose, status, inventory } = useLiveInventory()
  return (
    <>
      <PageHeader title={title} eyebrow="Flagsmith" description={description} actions={project && <ProjectSelect value={project.id} options={projects.data ?? []} onChange={choose} />} />
      {projects.isPending ? <LoadingState /> : projects.isError ? <ErrorState error={projects.error} onRetry={() => projects.refetch()} /> : !project ? (
        <Card><EmptyState title="Create a project first" action={<Button asChild variant="primary"><Link to="/app/projects">Projects</Link></Button>}>Flagsmith is connected per project.</EmptyState></Card>
      ) : status.isPending ? <LoadingState /> : status.isError ? <ErrorState error={status.error} onRetry={() => status.refetch()} /> : !status.data.connected ? (
        <Card>
          <EmptyState title={`Flagsmith isn’t connected for ${project.name}`} action={<Button asChild variant="primary"><Link to="/app/integrations/flagsmith">Connect Flagsmith</Link></Button>}>
            Connect with an organisation API key. It is verified with a live read, then encrypted.
          </EmptyState>
        </Card>
      ) : (
        <QueryBoundary query={inventory} rows={6}>{(inv) => children(inv, project.id)}</QueryBoundary>
      )}
    </>
  )
}

export function Flagsmith() {
  const releases = useReleases()
  return (
    <Frame title="Flagsmith control center" description="Features and segments as Flagsmith reports them right now. ReleaseMind changes only segment splits, and reads each one back.">
      {(inv) => (
        <div className="grid gap-5 lg:grid-cols-2">
          <Card>
            <CardHeader><CardTitle>Features · {inv.environment}</CardTitle><Button asChild variant="ghost" size="sm"><Link to="/app/flagsmith/features">All <ArrowRight className="size-3.5" aria-hidden /></Link></Button></CardHeader>
            {inv.features.length === 0 ? <EmptyState title="No features">Provision the rollout objects from the Flagsmith integration screen.</EmptyState> : (
              <ul className="divide-y divide-border">
                {inv.features.slice(0, 6).map((f) => (
                  <li key={f.id}><Link to={`/app/flagsmith/features/${encodeURIComponent(f.name)}`} className="flex items-center justify-between px-5 py-3 hover:bg-[oklch(1_0_0/0.025)]"><span className="flex items-center gap-2.5 font-mono text-body"><Flag className="size-4 text-text-faint" aria-hidden />{f.name}</span>{f.default_enabled ? <Badge tone="strong">on by default</Badge> : <Badge>off by default</Badge>}</Link></li>
                ))}
              </ul>
            )}
          </Card>
          <Card>
            <CardHeader><CardTitle>Segments</CardTitle><Button asChild variant="ghost" size="sm"><Link to="/app/flagsmith/segments">All <ArrowRight className="size-3.5" aria-hidden /></Link></Button></CardHeader>
            {inv.segments.length === 0 ? <EmptyState title="No segments" /> : (
              <ul className="divide-y divide-border">
                {inv.segments.slice(0, 6).map((s) => (
                  <li key={s.id}><Link to={`/app/flagsmith/segments/${s.id}`} className="block px-5 py-3 hover:bg-[oklch(1_0_0/0.025)]">
                    <div className="flex items-center justify-between"><span className="flex items-center gap-2.5 font-mono text-body"><Layers className="size-4 text-text-faint" aria-hidden />{s.name}</span><span className="font-mono text-small tabular text-muted-foreground">{s.split_percentage == null ? 'no split' : `${s.split_percentage}%`}</span></div>
                    {s.split_percentage != null && <div className="mt-2"><ExposureLadder value={s.split_percentage} /></div>}
                  </Link></li>
                ))}
              </ul>
            )}
          </Card>
          <Card className="lg:col-span-2">
            <CardHeader><CardTitle>Releases driving a split</CardTitle></CardHeader>
            <QueryBoundary query={releases} rows={3} empty={<EmptyState title="No releases yet" />}>
              {(items) => (
                <Table>
                  <thead><tr><Th>Release</Th><Th>Status</Th><Th>Verified exposure</Th><Th><span className="sr-only">Open</span></Th></tr></thead>
                  <tbody>{items.slice(0, 8).map((r) => (
                    <Tr key={r.id}>
                      <Td className="font-medium">{r.name}</Td>
                      <Td><StatusBadge status={r.status} /></Td>
                      <Td className="font-mono tabular">{r.current_percentage == null ? '—' : `${r.current_percentage}%`}</Td>
                      <Td className="text-right"><Button asChild variant="ghost" size="sm"><Link to={`/app/flagsmith/rollout/${r.id}`}>Rollout config</Link></Button></Td>
                    </Tr>
                  ))}</tbody>
                </Table>
              )}
            </QueryBoundary>
          </Card>
        </div>
      )}
    </Frame>
  )
}

export function Features() {
  return (
    <Frame title="Features" description="Every feature in the connected Flagsmith project, read live.">
      {(inv) => (
        <Card>
          {inv.features.length === 0 ? <EmptyState title="No features">Provision the rollout objects from the Flagsmith integration screen.</EmptyState> : (
            <Table>
              <thead><tr><Th>Feature</Th><Th>Default</Th><Th>Flagsmith id</Th></tr></thead>
              <tbody>{inv.features.map((f) => (
                <Tr key={f.id}>
                  <Td><Link className="font-mono hover:underline" to={`/app/flagsmith/features/${encodeURIComponent(f.name)}`}>{f.name}</Link></Td>
                  <Td>{f.default_enabled ? <Badge tone="strong">on</Badge> : <Badge>off</Badge>}</Td>
                  <Td className="font-mono text-muted-foreground tabular">{f.id}</Td>
                </Tr>
              ))}</tbody>
            </Table>
          )}
        </Card>
      )}
    </Frame>
  )
}

export function FeatureDetail() {
  const { featureKey = '' } = useParams()
  const key = decodeURIComponent(featureKey)
  const releases = useReleases()
  return (
    <Frame title={key} description="The feature as Flagsmith reports it, and the releases that use it.">
      {(inv) => {
        const f = inv.features.find((x) => x.name === key)
        if (!f) return <Card><EmptyState title="Not in this Flagsmith project">No feature named <code className="font-mono">{key}</code> was returned by the live inventory.</EmptyState></Card>
        return (
          <div className="space-y-5">
            <Card><CardBody>
              <dl className="grid gap-5 sm:grid-cols-3">
                <div><dt className="text-small text-text-faint">Environment</dt><dd className="mt-1">{inv.environment}</dd></div>
                <div><dt className="text-small text-text-faint">Default state</dt><dd className="mt-1">{f.default_enabled ? 'on' : 'off'}</dd></div>
                <div><dt className="text-small text-text-faint">Flagsmith id</dt><dd className="mt-1 font-mono tabular">{f.id}</dd></div>
              </dl>
            </CardBody></Card>
            <Card>
              <CardHeader><CardTitle>Releases</CardTitle></CardHeader>
              <QueryBoundary query={releases} rows={2} empty={<EmptyState title="No releases yet" />}>
                {(items) => (
                  <ul className="divide-y divide-border">{items.slice(0, 10).map((r) => (
                    <li key={r.id}><Link to={`/app/releases/${r.id}`} className="flex items-center justify-between px-5 py-3 hover:bg-[oklch(1_0_0/0.025)]"><span>{r.name}</span><StatusBadge status={r.status} /></Link></li>
                  ))}</ul>
                )}
              </QueryBoundary>
            </Card>
          </div>
        )
      }}
    </Frame>
  )
}

export function Segments() {
  return (
    <Frame title="Segments" description="Targeting segments in the connected project. A percentage split is what a release moves.">
      {(inv) => (
        <Card>
          {inv.segments.length === 0 ? <EmptyState title="No segments" /> : (
            <Table>
              <thead><tr><Th>Segment</Th><Th className="w-1/2">Current split</Th><Th>Flagsmith id</Th></tr></thead>
              <tbody>{inv.segments.map((s) => (
                <Tr key={s.id}>
                  <Td><Link className="font-mono hover:underline" to={`/app/flagsmith/segments/${s.id}`}>{s.name}</Link></Td>
                  <Td>{s.split_percentage == null ? <span className="text-muted-foreground">not a percentage split</span> : <div className="flex items-center gap-3"><div className="flex-1"><ExposureLadder value={s.split_percentage} /></div><span className="font-mono tabular">{s.split_percentage}%</span></div>}</Td>
                  <Td className="font-mono text-muted-foreground tabular">{s.id}</Td>
                </Tr>
              ))}</tbody>
            </Table>
          )}
        </Card>
      )}
    </Frame>
  )
}

export function SegmentDetail() {
  const { segmentId = '' } = useParams()
  return (
    <Frame title="Segment" description="Split percentage as Flagsmith reports it now. ReleaseMind writes this value and reads it back on every stage.">
      {(inv) => {
        const s = inv.segments.find((x) => String(x.id) === segmentId)
        if (!s) return <Card><EmptyState title="Segment not found">Segment {segmentId} is not in the live inventory.</EmptyState></Card>
        return (
          <Card><CardBody className="space-y-6">
            <div className="flex items-baseline justify-between"><h2 className="font-mono text-h2">{s.name}</h2><span className="font-mono text-small text-text-faint">#{s.id}</span></div>
            {s.split_percentage == null ? <p className="text-muted-foreground">This segment has no percentage-split rule, so a release cannot drive it.</p> : (
              <div><p className="text-small text-text-faint">Current split</p><p className="mt-1 font-mono text-display tabular">{s.split_percentage}%</p><div className="mt-4"><ExposureLadder value={s.split_percentage} /></div></div>
            )}
          </CardBody></Card>
        )
      }}
    </Frame>
  )
}

export function RolloutConfig() {
  const { releaseId = '' } = useParams()
  const q = useRelease(releaseId)
  return (
    <>
      <PageHeader title="Rollout configuration" eyebrow="Flagsmith" description="What this release writes to Flagsmith at each stage. Exposure moves only after the read-back matches." actions={<Button asChild variant="ghost"><Link to={`/app/releases/${releaseId}`}>Open release</Link></Button>} />
      <QueryBoundary query={q} rows={4}>
        {(r) => (
          <div className="space-y-5">
            <Card>
              <CardHeader><CardTitle>{r.name}</CardTitle><StatusBadge status={r.status} /></CardHeader>
              <CardBody className="space-y-6">
                <StageRail stages={r.stages} currentStageId={r.current_stage_id} />
                <dl className="grid gap-5 sm:grid-cols-4">
                  <div><dt className="text-small text-text-faint">Verified exposure</dt><dd className="mt-1 font-mono tabular">{r.current_percentage ?? '—'}%</dd></div>
                  <div><dt className="text-small text-text-faint">Window</dt><dd className="mt-1 font-mono tabular">{r.window_seconds} s</dd></div>
                  <div><dt className="text-small text-text-faint">Started</dt><dd className="mt-1">{r.started_at ? relativeTime(r.started_at) : 'not started'}</dd></div>
                  <div><dt className="text-small text-text-faint">Kill switch</dt><dd className="mt-1">{r.kill_switch_active ? 'active' : 'off'}</dd></div>
                </dl>
              </CardBody>
            </Card>
            <Card>
              <CardHeader><CardTitle>Mapped flags</CardTitle></CardHeader>
              {r.flags.length === 0 ? <EmptyState title="No flag mapped">A release needs a Flagsmith feature and segment before it can start.</EmptyState> : (
                <Table>
                  <thead><tr><Th>Feature</Th><Th>Segment written</Th><Th>Environment</Th></tr></thead>
                  <tbody>{r.flags.map((f) => (
                    <Tr key={f.feature_key}><Td className="font-mono">{f.feature_key}</Td><Td className="font-mono">{f.segment_key ?? '—'}</Td><Td>{f.environment}</Td></Tr>
                  ))}</tbody>
                </Table>
              )}
            </Card>
          </div>
        )}
      </QueryBoundary>
    </>
  )
}
