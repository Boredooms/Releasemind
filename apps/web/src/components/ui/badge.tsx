import type { HTMLAttributes } from 'react'
import { cva, type VariantProps } from 'class-variance-authority'
import { cn } from '@/lib/utils'

const badge = cva('inline-flex items-center gap-1.5 rounded-full border px-2 py-0.5 text-small font-medium tabular whitespace-nowrap', {
  variants: {
    tone: {
      neutral: 'border-border bg-neutral-subtle text-text-muted',
      strong: 'border-border-strong bg-surface-raised text-foreground',
      success: 'border-success/40 bg-success-subtle text-success',
      warning: 'border-warning/40 bg-warning-subtle text-warning',
      danger: 'border-danger/40 bg-danger-subtle text-danger',
      /** `unknown` is first-class: dashed outline, never styled like success. */
      unknown: 'border-dashed border-text-faint bg-transparent text-text-muted',
    },
  },
  defaultVariants: { tone: 'neutral' },
})

export function Badge({ className, tone, ...p }: HTMLAttributes<HTMLSpanElement> & VariantProps<typeof badge>) {
  return <span className={cn(badge({ tone }), className)} {...p} />
}