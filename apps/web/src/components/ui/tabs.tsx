import * as T from '@radix-ui/react-tabs'
import type { ComponentProps } from 'react'
import { cn } from '@/lib/utils'

export const Tabs = T.Root
export function TabsList({ className, ...p }: ComponentProps<typeof T.List>) {
  return <T.List className={cn('flex gap-1 border-b border-border', className)} {...p} />
}
export function TabsTrigger({ className, ...p }: ComponentProps<typeof T.Trigger>) {
  return (
    <T.Trigger
      className={cn(
        '-mb-px border-b-2 border-transparent px-3 py-2 text-body text-text-muted transition-colors duration-base ease-out hover:text-text data-[state=active]:border-text data-[state=active]:text-text',
        className,
      )}
      {...p}
    />
  )
}
export const TabsContent = T.Content