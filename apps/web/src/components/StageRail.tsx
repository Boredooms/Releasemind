import { Check, Pause, X } from 'lucide-react'
import { motion, useReducedMotion } from 'framer-motion'
import type { Stage } from '@/lib/types'
import { cn } from '@/lib/utils'
import { humanize } from '@/lib/format'

/** The rollout ladder. Exposure is only drawn as reached once a stage is verified `active`. */
export function StageRail({ stages, currentStageId }: { stages: Stage[]; currentStageId?: string | null }) {
  const reduce = useReducedMotion()
  return (
    <ol className="flex items-stretch gap-2" aria-label="Rollout stages">
      {stages.map((s) => {
        const active = s.status === 'active'
        const done = s.status === 'rolled_back' ? false : active
        const current = s.id === currentStageId
        return (
          <li
            key={s.id}
            aria-current={current ? 'step' : undefined}
            className={cn(
              'relative flex min-w-0 flex-1 flex-col gap-1 rounded-md border px-3 py-2 transition-colors duration-slow ease-out',
              current ? 'border-text bg-surface-raised' : 'border-border bg-surface-inset',
              s.status === 'failed' && 'border-danger/60',
              s.status === 'paused' && 'border-warning/60',
            )}
          >
            <div className="flex items-center justify-between">
              <span className="tabular text-h2 text-text">{s.percentage}%</span>
              {done && <Check className="size-4 text-success" aria-label="verified" />}
              {s.status === 'paused' && <Pause className="size-4 text-warning" aria-label="paused" />}
              {s.status === 'failed' && <X className="size-4 text-danger" aria-label="failed" />}
            </div>
            <span className="truncate text-small text-text-faint">{humanize(s.status)}</span>
            {current && !reduce && (
              <motion.span layoutId="stage-marker" className="absolute inset-x-2 -bottom-px h-px bg-text" transition={{ duration: 0.2, ease: [0.2, 0, 0, 1] }} />
            )}
          </li>
        )
      })}
    </ol>
  )
}