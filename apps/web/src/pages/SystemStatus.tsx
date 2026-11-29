import { RefreshCw } from 'lucide-react'
import { PageHeader } from '@/components/PageHeader'
import { QueryBoundary } from '@/components/QueryBoundary'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardBody, CardHeader, CardTitle } from '@/components/ui/card'
import { Table, Td, Th, Tr } from '@/components/ui/table'
import { relativeTime } from '@/lib/format'
import { useSystemStatus, type SystemStatus as Status } from '@/lib/telemetry'

/** Outbox lag above this many seconds makes the system degraded (same rule as the server). */
export const OUTBOX_LAG_LIMIT_SECONDS = 120

type Tone = 'success' | 'warning' | 'danger' | 'unknown' | 'neutral'
const TONE: Record<string, Tone> = { ok: 'success', configured: 'success', degraded: 'warning', down: 'danger', unreachable: 'danger', not_configured: 'neutral' }
const label = (v: string) => v.replace(/_/g, ' ')

export function outboxState(o: Status['outbox']): 'ok' | 'degraded' | 'unknown' {
  if (!o) return 'unknown'
  if (o.dead_letters > 0) return 'degraded'
  if (o.oldest_pending_seconds != null && o.oldest_pending_seconds > OUTBOX_LAG_LIMIT_SECONDS) return 'degraded'
  return 'ok'
}

export function StatusTable({ s }: { s: Status }) {
  const ob = outboxState(s.outbox)
  const rows: [string, string, string][] = [
    ['Database (PostgreSQL)', s.database, 'Durable source of truth. Down means nothing can change state.'],
    ['Redis', s.redis, s.redis === 'not_configured' ? 'Not configured for this process.' : 'Locks, rate limits and short-lived coordination. Ingest fails closed without it.'],
    ['Outbox', ob, s.outbox ? `${s.outbox.pending} pending · oldest ${s.outbox.oldest_pending_seconds ?? 0} s (limit ${OUTBOX_LAG_LIMIT_SECONDS} s) · ${s.outbox.dead_letters} dead-lettered` : 'Unknown: the database could not be read.'],
    ['AI insights', s.ai, s.ai === 'configured' ? 'Advisory only; never authorises a rollout.' : 'NVIDIA_API_KEY is not set on the control-plane; insights report that instead of guessing.'],
  ]
  return (
    <Table>
      <thead><tr><Th>Component</Th><Th>State</Th><Th>Detail</Th></tr></thead>
      <tbody>
        {rows.map(([name, state, detail]) => (
          <Tr key={name}>
            <Td className="font-medium">{name}</Td>
            <Td><Badge tone={TONE[state] ?? 'unknown'} data-testid={`state-${name.split(' ')[0].toLowerCase()}`}>{label(state)}</Badge></Td>
            <Td className="text-small text-text-muted">{detail}</Td>
          </Tr>
        ))}
      </tbody>
    </Table>
  )
}

export function SystemStatus() {
  const q = useSystemStatus()
  return (
    <>
      <PageHeader
        title="System status"
        eyebrow="Admin"
        description="Live dependency checks from the control-plane. The public /health/ready probe is separate and unchanged."
        actions={<Button onClick={() => q.refetch()} disabled={q.isFetching}><RefreshCw className="size-4" aria-hidden /> {q.isFetching ? 'Checking…' : 'Check now'}</Button>}
      />
      <QueryBoundary query={q} rows={4}>
        {(s) => (
          <div className="space-y-4">
            <Card>
              <CardBody className="flex flex-wrap items-center gap-4">
                <span className="label-micro">Overall</span>
                <Badge tone={TONE[s.status] ?? 'unknown'} data-testid="overall" className="text-body">{s.status}</Badge>
                <span className="text-small text-text-muted">{s.environment} · checked {relativeTime(s.checked_at)}</span>
              </CardBody>
            </Card>
            <Card>
              <CardHeader><CardTitle>Dependencies</CardTitle></CardHeader>
              <StatusTable s={s} />
            </Card>
          </div>
        )}
      </QueryBoundary>
    </>
  )
}
