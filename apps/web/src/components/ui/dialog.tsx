import * as D from '@radix-ui/react-dialog'
import { X } from 'lucide-react'
import type { ReactNode } from 'react'

export const Dialog = D.Root
export const DialogTrigger = D.Trigger
export const DialogClose = D.Close

/**
 * Centered modal (not origin-aware: it belongs to the page, not a trigger). Enters from 0.96 with a
 * short ease-out and exits faster than it enters; the scrim dims to focus.
 */
export function DialogContent({ title, description, children }: { title: string; description?: string; children: ReactNode }) {
  return (
    <D.Portal>
      <D.Overlay className="fixed inset-0 z-40 bg-black/70 backdrop-blur-sm data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=open]:duration-200 data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=closed]:duration-150" />
      <D.Content className="fixed left-1/2 top-1/2 z-50 w-[calc(100vw-2rem)] max-w-md -translate-x-1/2 -translate-y-1/2 rounded-2xl border border-border-strong bg-[var(--popover)] p-6 shadow-[0_24px_64px_-16px_oklch(0_0_0/0.8),inset_0_1px_0_oklch(1_0_0/0.06)] outline-none data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=open]:zoom-in-[0.96] data-[state=open]:duration-200 data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=closed]:zoom-out-[0.98] data-[state=closed]:duration-150">
        <div className="mb-5 flex items-start justify-between gap-4">
          <div>
            <D.Title className="text-h2 text-foreground">{title}</D.Title>
            {description ? <D.Description className="mt-1.5 text-body text-muted-foreground">{description}</D.Description> : <D.Description className="sr-only">{title}</D.Description>}
          </div>
          <D.Close aria-label="Close" className="rounded-md p-1 text-text-faint transition-[color,background-color,transform] duration-150 hover:bg-[var(--surface-raised)] hover:text-foreground active:scale-[0.94]">
            <X className="size-4" />
          </D.Close>
        </div>
        {children}
      </D.Content>
    </D.Portal>
  )
}
