import { CheckCircle2, CircleDashed, CircleHelp, CircleSlash, Clock, Loader2, OctagonX, PauseCircle, Undo2, XCircle } from 'lucide-react'
import type { ReactNode } from 'react'
import { Badge } from '@/components/ui/badge'
import { humanize } from '@/lib/format'

type Tone = 'neutral' | 'strong' | 'success' | 'warning' | 'danger' | 'unknown'
const icon = (I: typeof Clock) => <I className="size-3.5" aria-hidden />

const RELEASE: Record<string, [Tone, ReactNode]> = {
  draft: ['neutral', icon(CircleDashed)],
  analyzing: ['neutral', <Loader2 key="a" className="size-3.5 animate-spin" aria-hidden />],
  ready: ['strong', icon(CheckCircle2)],
  running: ['strong', icon(Loader2)],
  awaiting_approval: ['warning', icon(Clock)],
  paused: ['warning', icon(PauseCircle)],
  rolling_back: ['warning', icon(Undo2)],
  rolled_back: ['neutral', icon(Undo2)],
  completed: ['success', icon(CheckCircle2)],
  cancelled: ['neutral', icon(CircleSlash)],
  failed: ['danger', icon(OctagonX)],
}

export function StatusBadge({ status }: { status: string }) {
  const [tone, glyph] = RELEASE[status] ?? ['unknown', icon(CircleHelp)]
  return (
    <Badge tone={tone}>
      {glyph}
      {humanize(status)}
    </Badge>
  )
}

export function DecisionBadge({ result }: { result: 'pass' | 'block' | 'unknown' }) {
  if (result === 'pass') return <Badge tone="success"><CheckCircle2 className="size-3.5" aria-hidden />Pass</Badge>
  if (result === 'block') return <Badge tone="danger"><XCircle className="size-3.5" aria-hidden />Block</Badge>
  return <Badge tone="unknown"><CircleHelp className="size-3.5" aria-hidden />Unknown</Badge>
}

const SEV: Record<string, Tone> = { minor: 'neutral', major: 'warning', critical: 'danger' }
export function SeverityBadge({ severity }: { severity: string }) {
  return <Badge tone={SEV[severity] ?? 'neutral'}>{humanize(severity)}</Badge>
}

const APPROVAL: Record<string, Tone> = { pending: 'warning', approved: 'success', rejected: 'danger', expired: 'neutral', cancelled: 'neutral' }
export function ApprovalBadge({ status }: { status: string }) {
  return <Badge tone={APPROVAL[status] ?? 'unknown'}>{humanize(status)}</Badge>
}