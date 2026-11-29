import * as T from '@radix-ui/react-tabs'
import type { ComponentProps } from 'react'
import { cn } from '@/lib/utils'

export const Tabs = T.Root
/** Segmented tabs: the active tab is a raised chip, so the selection reads without an underline. */
export function TabsList({ className, ...p }: ComponentProps<typeof T.List>) {
  return <T.List className={cn('inline-flex gap-0.5 rounded-xl border border-border bg-[var(--background-subtle)] p-1', className)} {...p} />
}
export function TabsTrigger({ className, ...p }: ComponentProps<typeof T.Trigger>) {
  return (
    <T.Trigger
      className={cn(
        'rounded-lg px-3 py-1.5 text-body text-muted-foreground outline-none transition-[color,background-color,box-shadow,transform] duration-150 ease-out hover:text-foreground active:scale-[0.97]',
        'focus-visible:ring-2 focus-visible:ring-ring data-[state=active]:bg-[var(--surface-raised)] data-[state=active]:text-foreground data-[state=active]:shadow-[inset_0_1px_0_oklch(1_0_0/0.06)]',
        className,
      )}
      {...p}
    />
  )
}
export function TabsContent({ className, ...p }: ComponentProps<typeof T.Content>) {
  return <T.Content className={cn('outline-none data-[state=active]:animate-in data-[state=active]:fade-in-0 data-[state=active]:duration-200', className)} {...p} />
}