import { useState } from 'react'
import { Link, useParams, useSearchParams } from 'react-router-dom'
import { Countdown } from '@/components/Countdown'
import { Badge } from '@/components/ui/badge'
import { useApprovalNotifications } from '@/lib/admin-queries'
import { CardHeader, CardTitle } from '@/components/ui/card'
import { toast } from 'sonner'
import { Check, X } from 'lucide-react'
import { PageHeader } from '@/components/PageHeader'
import { QueryBoundary } from '@/components/QueryBoundary'
import { ApprovalBadge } from '@/components/status'
import { EmptyState } from '@/components/states'
import { Button } from '@/components/ui/button'
import { Card, CardBody } from '@/components/ui/card'
import { Dialog, DialogClose, DialogContent } from '@/components/ui/dialog'
import { Textarea } from '@/components/ui/input'
import { Table, Td, Th, Tr } from '@/components/ui/table'
import { ApiError } from '@/lib/api'
import { absoluteTime, relativeTime } from '@/lib/format'
import { useApprovals, useDecideApproval, useMe } from '@/lib/queries'
import type { Approval } from '@/lib/types'
import { useUi } from '@/stores/ui'

const MESSAGES: Record<string, string> = {
  'approval.self_approval_forbidden': 'You requested this advance, so you cannot approve it. An owner can allow self-approval in Organisation settings.',
  'approval.expired': 'This approval has expired. A new request is needed.',
  'approval.evidence_stale': 'The pass decision is too old. Wait for a fresh window.',
  'approval.not_pending': 'This approval was already decided.',
}

function useCanDecide() {
  const me = useMe()
  const org = useUi((s) => s.activeOrgId)
  return !!me.data?.organizations.find((o) => o.id === org)?.permissions.includes('approval:decide')
}

function DecideButtons({ a }: { a: Approval }) {
  const decide = useDecideApproval()
  const [mode, setMode] = useState<null | 'approve' | 'reject'>(null)
  const [reason, setReason] = useState('')
  if (a.status !== 'pending') return null
  const run = async () => {
    try {
      await decide.mutateAsync({ id: a.id, approve: mode === 'approve', reason: reason.trim() || undefined })
      toast.success(mode === 'approve' ? 'Approved. The orchestrator will apply and verify the stage.' : 'Rejected. The ladder stays where it is.')
      setMode(null)
      setReason('')
    } catch (e) {
      toast.error(e instanceof ApiError ? (MESSAGES[e.code] ?? e.message) : 'Decision failed')
    }
  }
  return (
    <>
      <div className="flex gap-2">
        <Button size="sm" variant="primary" onClick={() => setMode('approve')}><Check className="size-3.5" aria-hidden />Approve</Button>
        <Button size="sm" variant="danger" onClick={() => setMode('reject')}><X className="size-3.5" aria-hidden />Reject</Button>
      </div>
      <Dialog open={mode !== null} onOpenChange={(o) => !o && setMode(null)}>
        <DialogContent title={mode === 'approve' ? `Approve ${a.from_percentage}% → ${a.to_percentage}%` : 'Reject advance'} description={`${a.release_name}. Approval needs fresh passing evidence and is recorded in the audit log.`}>
          <label htmlFor="why" className="text-small font-medium text-text-muted">{mode === 'reject' ? 'Reason (required, at least 10 characters, recorded in the audit log)' : 'Note (optional)'}</label>
          <Textarea id="why" className="mt-1.5" value={reason} onChange={(e) => setReason(e.target.value)} />
          <div className="mt-4 flex justify-end gap-2">
            <DialogClose asChild><Button variant="ghost">Cancel</Button></DialogClose>
            <Button variant={mode === 'reject' ? 'danger' : 'primary'} disabled={decide.isPending || (mode === 'reject' && reason.trim().length < 10)} onClick={run}>{mode === 'approve' ? 'Approve' : 'Reject'}</Button>
          </div>
        </DialogContent>
      </Dialog>
    </>
  )
}

const FILTERS = ['pending', 'approved', 'rejected', 'expired', 'all'] as const
export function Approvals() {
  const q = useApprovals()
  const can = useCanDecide()
  const [params, setParams] = useSearchParams()
  const filter = (FILTERS as readonly string[]).includes(params.get('status') ?? '') ? (params.get('status') as (typeof FILTERS)[number]) : 'pending'
  const counts = Object.fromEntries(FILTERS.map((f) => [f, f === 'all' ? q.data?.length ?? 0 : q.data?.filter((a) => a.status === f).length ?? 0]))
  return (
    <>
      <PageHeader title="Approvals" eyebrow="Operate" description="Stage advances wait here. Approvals expire after their TTL and need fresh passing evidence." />
      <div className="mb-3 flex gap-1" role="tablist" aria-label="Approval status">
        {FILTERS.map((f) => (
          <Button key={f} size="sm" role="tab" aria-selected={f === filter} variant={f === filter ? 'primary' : 'ghost'} onClick={() => setParams({ status: f }, { replace: true })}>
            {f} <span className="tabular text-text-faint">{q.data ? counts[f] : ''}</span>
          </Button>
        ))}
      </div>
      <Card>
        <QueryBoundary
          query={q}
          isEmpty={(d) => (filter === 'all' ? d : d.filter((a) => a.status === filter)).length === 0}
          empty={<EmptyState title={filter === 'pending' ? 'Nothing awaiting approval' : `No ${filter} approvals`}>Approvals are requested automatically when a stage passes its guardrails.</EmptyState>}
        >
          {(all) => {
            const items = filter === 'all' ? all : all.filter((a) => a.status === filter)
            return (
            <Table>
              <thead><tr><Th>Release</Th><Th>Advance</Th><Th>Status</Th><Th>Time left / decided</Th>{can && <Th><span className="sr-only">Actions</span></Th>}</tr></thead>
              <tbody>
                {items.map((a) => (
                  <Tr key={a.id}>
                    <Td><Link className="font-medium hover:underline" to={`/app/approvals/${a.id}`}>{a.release_name}</Link></Td>
                    <Td className="tabular">{a.from_percentage}% → {a.to_percentage}%</Td>
                    <Td><ApprovalBadge status={a.status} /></Td>
                    <Td className="text-text-muted">{a.status === 'pending' ? <Countdown requestedAt={a.requested_at} expiresAt={a.expires_at} /> : a.decided_at ? relativeTime(a.decided_at) : a.status === 'expired' ? `expired ${relativeTime(a.expires_at)}` : '—'}</Td>
                    {can && <Td className="text-right"><DecideButtons a={a} /></Td>}
                  </Tr>
                ))}
              </tbody>
            </Table>
            )
          }}
        </QueryBoundary>
      </Card>
    </>
  )
}

/** Email status per recipient: our send result, then Resend's latest delivery event. */
export function NotificationStatus({ approvalId }: { approvalId: string }) {
  const q = useApprovalNotifications(approvalId)
  return (
    <Card className="mt-4">
      <CardHeader><CardTitle>Notifications</CardTitle></CardHeader>
      <QueryBoundary query={q} rows={2} empty={<EmptyState title="No email sent yet">The notifier picks up new approval requests within a few seconds.</EmptyState>}>
        {(items) => (
          <Table>
            <thead><tr><Th>Recipient</Th><Th>Send</Th><Th>Delivery</Th><Th>Attempts</Th><Th>When</Th></tr></thead>
            <tbody>
              {items.map((n) => (
                <Tr key={n.id}>
                  <Td className="font-mono text-small">{n.recipient_hint ?? 'hidden'}</Td>
                  <Td><Badge tone={n.status === 'sent' ? 'success' : n.status === 'failed' ? 'danger' : 'neutral'}>{n.status}</Badge>{n.error && <p className="text-small text-danger">{n.error}</p>}</Td>
                  <Td data-testid="delivery">{n.delivery_status ? <Badge tone={n.delivery_status === 'delivered' ? 'success' : ['bounced', 'complained', 'failed'].includes(n.delivery_status) ? 'danger' : 'warning'}>{n.delivery_status.replace(/_/g, ' ')}</Badge> : n.status === 'sent' ? <span className="text-text-faint">checking…</span> : '—'}</Td>
                  <Td className="tabular">{n.attempts}</Td>
                  <Td className="text-text-muted">{relativeTime(n.attempted_at)}</Td>
                </Tr>
              ))}
            </tbody>
          </Table>
        )}
      </QueryBoundary>
    </Card>
  )
}
export function ApprovalDetail() {
  const { approvalId = '' } = useParams()
  const q = useApprovals()
  const can = useCanDecide()
  return (
    <QueryBoundary query={q} isEmpty={(d) => !d.some((a) => a.id === approvalId)} empty={<EmptyState title="Approval not found">It may belong to another organisation.</EmptyState>}>
      {(items) => {
        const a = items.find((x) => x.id === approvalId)!
        return (
          <>
            <PageHeader title={`${a.release_name}: ${a.from_percentage}% → ${a.to_percentage}%`} eyebrow="Approval" actions={<ApprovalBadge status={a.status} />} />
            <Card>
              <CardBody>
                <dl className="grid gap-5 sm:grid-cols-2 lg:grid-cols-4">
                  <div><dt className="label-micro">Kind</dt><dd className="mt-1">{a.kind.replace('_', ' ')}</dd></div>
                  <div><dt className="label-micro">Requested</dt><dd className="mt-1">{absoluteTime(a.requested_at)}</dd></div>
                  <div><dt className="label-micro">Expires</dt><dd className="mt-1">{a.status === 'pending' ? <Countdown requestedAt={a.requested_at} expiresAt={a.expires_at} /> : absoluteTime(a.expires_at)}</dd></div>
                  <div><dt className="label-micro">Decided</dt><dd className="mt-1">{a.decided_at ? absoluteTime(a.decided_at) : '—'}</dd></div>
                </dl>
                {a.reason && <p className="mt-4 text-body text-text-muted">Note: {a.reason}</p>}
                <div className="mt-5 flex items-center gap-3">
                  {can && <DecideButtons a={a} />}
                  <Button asChild variant="ghost"><Link to={`/app/releases/${a.release_id}?tab=evidence`}>View evidence</Link></Button>
                </div>
              </CardBody>
            </Card>
            <NotificationStatus approvalId={a.id} />
          </>
        )
      }}
    </QueryBoundary>
  )
}
