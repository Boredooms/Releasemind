import * as T from '@radix-ui/react-tooltip'
import type { ReactNode } from 'react'

export const TooltipProvider = T.Provider

export function Tip({ label, children }: { label: string; children: ReactNode }) {
  return (
    <T.Root delayDuration={300}>
      <T.Trigger asChild>{children}</T.Trigger>
      <T.Portal>
        <T.Content sideOffset={6} className="z-[60] rounded-md border border-border-strong bg-surface-raised px-2 py-1 text-small text-text shadow-lg">
          {label}
        </T.Content>
      </T.Portal>
    </T.Root>
  )
}