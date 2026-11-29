import type { HTMLAttributes } from 'react'
import { cn } from '@/lib/utils'

/** A surface one step above the page. The faint top highlight reads as light on a raised edge. */
export function Card({ className, ...p }: HTMLAttributes<HTMLDivElement>) {
  return (
    <div
      className={cn('rounded-xl border border-border bg-[var(--background-subtle)] shadow-[inset_0_1px_0_oklch(1_0_0/0.04)]', className)}
      {...p}
    />
  )
}
export function CardHeader({ className, ...p }: HTMLAttributes<HTMLDivElement>) {
  return <div className={cn('flex items-center justify-between gap-3 border-b border-border px-5 py-3.5', className)} {...p} />
}
export function CardTitle({ className, ...p }: HTMLAttributes<HTMLHeadingElement>) {
  return <h3 className={cn('text-h3 text-foreground', className)} {...p} />
}
export function CardBody({ className, ...p }: HTMLAttributes<HTMLDivElement>) {
  return <div className={cn('p-5', className)} {...p} />
}
