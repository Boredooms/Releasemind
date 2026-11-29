import type { HTMLAttributes } from 'react'
import SmoothSkeleton from '@/components/smoothui/skeleton'
import { cn } from '@/lib/utils'

export function Skeleton({ className, ...p }: HTMLAttributes<HTMLDivElement>) {
  return <SmoothSkeleton aria-hidden shimmer className={cn('rounded-md bg-[var(--surface)]', className)} {...p} />
}
