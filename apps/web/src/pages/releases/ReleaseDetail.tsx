import { useState } from 'react'
import { Link, useParams, useSearchParams } from 'react-router-dom'
import { toast } from 'sonner'
import { Pause, Play, RotateCcw, Rocket, ScanSearch, Ban } from 'lucide-react'
import { PageHeader } from '@/components/PageHeader'
import { QueryBoundary } from '@/components/QueryBoundary'
import { StageRail } from '@/components/StageRail'
import { ApprovalBadge, DecisionBadge, StatusBadge } from '@/components/status'
import { EmptyState, ErrorState, LoadingState, UnknownState } from '@/components/states'
import { Button } from '@/components/ui/button'
import { Card, CardBody, CardHeader, CardTitle } from '@/components/ui/card'
import { Dialog, DialogClose, DialogContent } from '@/components/ui/dialog'
import { Textarea } from '@/components/ui/input'
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs'
import { Table, Td, Th, Tr } from '@/components/ui/table'
import { ApiError } from '@/lib/api'
import { absoluteTime, humanize, relativeTime } from '@/lib/format'
import { useApprovals, useDecisions, useRelease, useReleaseCommand, useTimeline } from '@/lib/queries'
import { useEnrich, useReleaseChanges } from '@/lib/integration-queries'
import { Input } from '@/components/ui/input'
import { CiBadge } from '@/pages/Integrations'
import { Badge } from '@/components/ui/badge'
import { AiSummary } from '@/components/AiSummary'

const ACTIONS: Record<string, { label: string; icon: typeof Play; needsReason: boolean; variant: 'primary' | 'secondary' | 'danger'; hint: string }> = {
  analyze: { label: 'Analyze', icon: ScanSearch, needsReason: false, variant: 'secondary', hint: 'Score risk from linked changes.' },
  start: { label: 'Start rollout', icon: Rocket, needsReason: false, variant: 'primary', hint: 'Authorises stage 1. Exposure stays at 0% until the provider write is verified.' },
  pause: { label: 'Pause', icon: Pause, needsReason: true, variant: 'secondary', hint: 'Halts monitoring-driven advancement. Exposure does not change.' },
  resume: { label: 'Resume', icon: Play, needsReason: false, variant: 'primary', hint: 'Restarts the telemetry window at the same exposure.' },
  rollback: { label: 'Roll back', icon: RotateCcw, needsReason: true, variant: 'danger', hint: 'Returns to the previously verified stage.' },
  cancel: { label: 'Cancel', icon: Ban, needsReason: false, variant: 'secondary', hint: 'Only before the rollout starts.' },
}

function ActionButton({ id, action }: { id: string; action: string }) {
  const meta = ACTIONS[action]
  const cmd = useReleaseCommand(id)
  const [open, setOpen] = useState(false)
  const [reason, setReason] = useState('')
  if (!meta) return null
  const Icon = meta.icon
  const run = async () => {
    try {
      await cmd.mutateAsync({ action, reason: reason.trim() || undefined })
      toast.success(`${meta.label} accepted`)
      setOpen(false)
      setReason('')
    } catch (e) {
      toast.error(e instanceof ApiError ? (e.code === 'release.invalid_transition' ? 'The release changed state. Refreshing.' : e.message) : `${meta.label} failed`)
    }
  }
  const tooShort = meta.needsReason && reason.trim().length < 10
  return (
    <>
      <Button variant={meta.variant} onClick={() => (meta.needsReason ? setOpen(true) : run())} disabled={cmd.isPending} title={meta.hint}>
        <Icon className="size-4" aria-hidden /> {meta.label}
      </Button>
      <Dialog open={open} onOpenChange={setOpen}>
        <DialogContent title={`${meta.label} release`} description={meta.hint}>
          <label htmlFor="reason" className="text-small font-medium text-text-muted">Reason (at least 10 characters, recorded in the audit log)</label>
          <Textarea id="reason" className="mt-1.5" value={reason} onChange={(e) => setReason(e.target.value)} placeholder="P95 regression in the canary segment" />
          <div className="mt-4 flex justify-end gap-2">
            <DialogClose asChild><Button variant="ghost">Cancel</Button></DialogClose>
            <Button variant={meta.variant === 'danger' ? 'danger' : 'primary'} disabled={tooShort || cmd.isPending} onClick={run}>{meta.label}</Button>
          </div>
        </DialogContent>
      </Dialog>
    </>
  )
}

function Fact({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div>
      <dt className="label-micro">{label}</dt>
      <dd className="mt-1 text-body text-text">{children}</dd>
    </div>
  )
}

function Evidence({ releaseId }: { releaseId: string }) {
  const decisions = useDecisions()
  if (decisions.isPending) return <LoadingState rows={3} />
  if (decisions.isError) return <ErrorState error={decisions.error} onRetry={() => decisions.refetch()} />
  const mine = decisions.data.filter((d) => d.release_id === releaseId)
  if (mine.length === 0)
    return <UnknownState title="No decision yet">No telemetry window has closed for this release, so there is nothing to pass or block. This is unknown, not healthy.</UnknownState>
  const latest = mine[0]
  return (
    <div className="space-y-4 p-4">
      <div className="flex flex-wrap items-center gap-3">
        <DecisionBadge result={latest.result} />
        <span className="text-small text-text-muted">{latest.sample_count} samples · {latest.telemetry_source} · evaluator {latest.evaluator_version} · {relativeTime(latest.evaluated_at)}</span>
        {!latest.sufficient && <span className="text-small text-warning">Insufficient sample count</span>}
      </div>
      <Table>
        <thead><tr><Th>Check</Th><Th>Observed</Th><Th>Limit</Th><Th>Result</Th></tr></thead>
        <tbody>
          {latest.checks.map((c) => (
            <Tr key={c.name}>
              <Td>{humanize(c.name)}</Td>
              <Td className="tabular">{c.observed ?? 'unknown'}</Td>
              <Td className="tabular text-text-muted">{c.comparator} {c.threshold}</Td>
              <Td>{c.passed == null ? <DecisionBadge result="unknown" /> : c.passed ? <DecisionBadge result="pass" /> : <DecisionBadge result="block" />}</Td>
            </Tr>
          ))}
        </tbody>
      </Table>
    </div>
  )
}

function Timeline({ id }: { id: string }) {
  const tl = useTimeline(id)
  return (
    <QueryBoundary query={tl} empty={<EmptyState title="No events yet" />} rows={4}>
      {(items) => (
        <ol className="relative space-y-0 p-4">
          {items.map((e) => (
            <li key={e.id} className="relative flex gap-4 border-l border-border pb-5 pl-5 last:pb-0">
              <span className="absolute left-[-5px] top-1.5 size-2.5 rounded-full border border-border-strong bg-surface-raised" aria-hidden />
              <div className="min-w-0">
                <p className="font-mono text-small text-text">{e.action}</p>
                <p className="text-small text-text-faint">{e.actor_label ?? e.actor_type} · <time dateTime={e.occurred_at}>{absoluteTime(e.occurred_at)}</time></p>
              </div>
            </li>
          ))}
        </ol>
      )}
    </QueryBoundary>
  )
}

function Changes({ releaseId, projectId }: { releaseId: string; projectId: string }) {
  const q = useReleaseChanges(releaseId)
  const enrich = useEnrich()
  const [num, setNum] = useState('')
  const link = () =>
    enrich.mutate({ project_id: projectId, release_id: releaseId, pull_number: Number(num) }, {
      onSuccess: () => { toast.success(`Linked pull request #${num}`); setNum('') },
      onError: (e) => toast.error(e instanceof ApiError ? e.message : 'Could not link the pull request'),
    })
  return (
    <div>
      <div className="flex flex-wrap items-end gap-2 border-b border-border p-4">
        <div className="w-40"><label htmlFor="pr-num" className="text-small text-text-muted">Pull request number</label><Input id="pr-num" inputMode="numeric" className="mt-1 font-mono" value={num} onChange={(e) => setNum(e.target.value.replace(/\D/g, ''))} /></div>
        <Button disabled={!num || enrich.isPending} onClick={link}>{enrich.isPending ? 'Reading GitHub…' : 'Link from GitHub'}</Button>
        <p className="text-small text-text-faint">Webhooks link pull requests automatically; use this to attach one opened before the release existed.</p>
      </div>
      <QueryBoundary query={q} isEmpty={(d) => d.items.length === 0} empty={<EmptyState title="No linked changes">Pull requests on the project repository are linked here when GitHub delivers their webhook.</EmptyState>} rows={3}>
        {(d) => (
          <Table>
            <thead><tr><Th>Change</Th><Th>State</Th><Th>CI</Th><Th>Checks</Th><Th>Diff</Th><Th>Updated</Th></tr></thead>
            <tbody>
              {d.items.map((c) => (
                <Tr key={c.id}>
                  <Td>{c.pr_url ? <a className="font-medium hover:underline" href={c.pr_url} target="_blank" rel="noreferrer">#{c.pr_number} {c.title}</a> : <span className="font-medium">{c.title ?? c.commit_sha.slice(0, 7)}</span>}<p className="font-mono text-small text-text-faint">{c.commit_sha.slice(0, 7)} → {c.base_branch ?? '—'} · {c.author ?? 'unknown author'}</p></Td>
                  <Td>{c.pr_state ? <Badge tone={c.pr_state === 'open' ? 'strong' : 'neutral'}>{c.pr_state}</Badge> : '—'}</Td>
                  <Td><CiBadge status={c.ci_status} /></Td>
                  <Td className="text-small text-text-muted">{c.checks?.length ? c.checks.map((k) => `${k.name}: ${k.conclusion ?? k.status}`).join(', ') : 'none reported'}</Td>
                  <Td className="tabular text-small">{c.files_changed == null ? '—' : <>{c.files_changed} files <span className="text-success">+{c.additions ?? 0}</span> <span className="text-danger">−{c.deletions ?? 0}</span></>}</Td>
                  <Td className="text-text-muted">{relativeTime(c.updated_at)}</Td>
                </Tr>
              ))}
            </tbody>
          </Table>
        )}
      </QueryBoundary>
    </div>
  )
}export function ReleaseDetail() {
  const { releaseId = '' } = useParams()
  const [params, setParams] = useSearchParams()
  const q = useRelease(releaseId)
  const approvals = useApprovals()
  const tab = params.get('tab') ?? 'overview'
  const pending = approvals.data?.find((a) => a.release_id === releaseId && a.status === 'pending')

  return (
    <QueryBoundary query={q} rows={6}>
      {(r) => (
        <>
          <PageHeader
            title={r.name}
            eyebrow={`${r.environment} release`}
            description={`Version ${r.version} · created ${relativeTime(r.created_at)}`}
            actions={
              <>
                <StatusBadge status={r.status} />
                <Button asChild variant="ghost"><Link to={`/app/observatory/${r.id}`}>Telemetry</Link></Button>
                {r.available_actions.map((a) => <ActionButton key={a} id={r.id} action={a} />)}
              </>
            }
          />
          {pending && (
            <Card className="mb-4 border-warning/40">
              <CardBody className="flex flex-wrap items-center justify-between gap-3">
                <p className="text-body">
                  <ApprovalBadge status="pending" /> <span className="ml-2">Advance {pending.from_percentage}% → {pending.to_percentage}% awaits approval. Expires {relativeTime(pending.expires_at)}.</span>
                </p>
                <Button asChild><Link to={`/app/approvals/${pending.id}`}>Review</Link></Button>
              </CardBody>
            </Card>
          )}
          <Tabs value={tab} onValueChange={(v) => setParams({ tab: v }, { replace: true })}>
            <TabsList className="mb-4">
              <TabsTrigger value="overview">Overview</TabsTrigger>
              <TabsTrigger value="evidence">Evidence</TabsTrigger>
              <TabsTrigger value="ai">AI summary</TabsTrigger>
              <TabsTrigger value="changes">Changes</TabsTrigger>
              <TabsTrigger value="policy">Policy</TabsTrigger>
              <TabsTrigger value="timeline">Timeline</TabsTrigger>
            </TabsList>
            <TabsContent value="overview" className="space-y-4">
              <Card>
                <CardHeader><CardTitle>Rollout</CardTitle><span className="tabular text-small text-text-muted">Verified {r.current_percentage ?? '—'}% · target {r.target_percentage ?? '—'}%</span></CardHeader>
                <CardBody><StageRail stages={r.stages} currentStageId={r.current_stage_id} /></CardBody>
              </Card>
              <Card>
                <CardBody>
                  <dl className="grid gap-5 sm:grid-cols-2 lg:grid-cols-4">
                    <Fact label="Status"><StatusBadge status={r.status} /></Fact>
                    <Fact label="Window">{r.window_seconds} s</Fact>
                    <Fact label="Started">{absoluteTime(r.started_at)}</Fact>
                    <Fact label="Kill switch">{r.kill_switch_active ? 'Active' : 'Off'}</Fact>
                    <Fact label="Feature">{r.flags.length ? r.flags.map((f) => <code key={f.feature_key} className="block font-mono text-small">{f.feature_key}{f.segment_key ? ` · ${f.segment_key}` : ''}</code>) : <span className="text-warning">None mapped</span>}</Fact>
                  </dl>
                </CardBody>
              </Card>
            </TabsContent>
            <TabsContent value="ai"><AiSummary releaseId={r.id} /></TabsContent>
            <TabsContent value="evidence"><Card><Evidence releaseId={r.id} /></Card></TabsContent>
            <TabsContent value="changes"><Card><Changes releaseId={r.id} projectId={r.project_id} /></Card></TabsContent>
            <TabsContent value="policy">
              <Card>
                <CardHeader><CardTitle>Policy snapshot</CardTitle><code className="font-mono text-small text-text-faint">{r.policy_snapshot_hash.slice(0, 22)}…</code></CardHeader>
                <Table>
                  <thead><tr><Th>Setting</Th><Th>Value</Th></tr></thead>
                  <tbody>
                    {Object.entries(r.policy_snapshot).map(([k, v]) => (
                      <Tr key={k}><Td>{humanize(k)}</Td><Td className="tabular font-mono text-small">{String(v)}</Td></Tr>
                    ))}
                  </tbody>
                </Table>
                <p className="border-t border-border px-4 py-3 text-small text-text-faint">Frozen at creation. Thresholds cannot be loosened after the release starts.</p>
              </Card>
            </TabsContent>
            <TabsContent value="timeline"><Card><Timeline id={r.id} /></Card></TabsContent>
          </Tabs>
        </>
      )}
    </QueryBoundary>
  )
}

export function ReleaseTimeline() {
  const { releaseId = '' } = useParams()
  return (
    <>
      <PageHeader title="Release timeline" eyebrow="Audit trail" description="Every transition, approval and operator action, in order." actions={<Button asChild><Link to={`/app/releases/${releaseId}`}>Back to release</Link></Button>} />
      <Card><Timeline id={releaseId} /></Card>
    </>
  )
}
