import { AlertTriangle, CircleHelp, Inbox, Lock, PlugZap, RefreshCw } from 'lucide-react'
import type { ReactNode } from 'react'
import { Button } from '@/components/ui/button'
import { Skeleton } from '@/components/ui/skeleton'
import { ApiError } from '@/lib/api'

function Frame({ icon, title, children, tone = 'text-text-faint' }: { icon: ReactNode; title: string; children?: ReactNode; tone?: string }) {
  return (
    <div role="status" className="flex flex-col items-center justify-center gap-3 px-6 py-16 text-center">
      <div className={`grid size-12 place-items-center rounded-2xl border border-border bg-[var(--surface)] shadow-[inset_0_1px_0_oklch(1_0_0/0.05)] [&_svg]:size-5 ${tone}`}>{icon}</div>
      <p className="mt-1 text-h3 text-foreground">{title}</p>
      {children && <div className="max-w-md text-body text-muted-foreground">{children}</div>}
    </div>
  )
}

export function LoadingState({ rows = 5, label = 'Loading' }: { rows?: number; label?: string }) {
  return (
    <div role="status" aria-label={label} className="space-y-2 p-4">
      <span className="sr-only">{label}…</span>
      {Array.from({ length: rows }, (_, i) => (
        <Skeleton key={i} className="h-9 w-full" />
      ))}
    </div>
  )
}

export function EmptyState({ title, children, action }: { title: string; children?: ReactNode; action?: ReactNode }) {
  return (
    <Frame icon={<Inbox className="size-8" aria-hidden />} title={title}>
      {children}
      {action && <div className="mt-4">{action}</div>}
    </Frame>
  )
}

export function ErrorState({ error, onRetry }: { error: unknown; onRetry?: () => void }) {
  const e = error instanceof ApiError ? error : null
  if (e?.status === 403) return <ForbiddenState permission={e.details?.[0]?.issue} />
  return (
    <Frame icon={<AlertTriangle className="size-8" aria-hidden />} title={e?.status === 0 ? 'Control plane unreachable' : 'Something went wrong'} tone="text-danger">
      <p>{e?.message ?? 'The request failed.'}</p>
      {e?.code && <p className="mt-1 font-mono text-small text-text-faint">{e.code}{e.requestId ? ` · ${e.requestId}` : ''}</p>}
      {onRetry && (
        <Button className="mt-4" onClick={onRetry}>
          <RefreshCw className="size-4" aria-hidden /> Retry
        </Button>
      )}
    </Frame>
  )
}

export function ForbiddenState({ permission }: { permission?: string }) {
  return (
    <Frame icon={<Lock className="size-8" aria-hidden />} title="You don’t have access to this">
      Your role does not include {permission ? <code className="font-mono text-text">{permission}</code> : 'the required permission'}. Ask an organisation admin.
    </Frame>
  )
}

/** Telemetry/health that cannot be determined. Never rendered as healthy or zero. */
export function UnknownState({ title = 'Unknown', children }: { title?: string; children?: ReactNode }) {
  return (
    <Frame icon={<CircleHelp className="size-8" aria-hidden />} title={title}>
      {children ?? 'There is not enough fresh evidence to decide. Unknown never counts as healthy.'}
    </Frame>
  )
}

/** A capability whose backend has not shipped yet. Honest placeholder, no fake data. */
export function NotConnected({ capability, milestone, endpoint, children }: { capability: string; milestone: string; endpoint?: string; children?: ReactNode }) {
  return (
    <Frame icon={<PlugZap className="size-8" aria-hidden />} title={`${capability} isn’t connected yet`}>
      <p>{children ?? 'The backend for this screen has not shipped.'}</p>
      <p className="mt-2 text-small text-text-faint">
        Planned in {milestone}
        {endpoint && <> · <code className="font-mono">{endpoint}</code></>}
      </p>
    </Frame>
  )
}