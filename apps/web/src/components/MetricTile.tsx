import type { ReactNode } from 'react'
import { Card } from '@/components/ui/card'
import { Skeleton } from '@/components/ui/skeleton'

export function MetricTile({ label, value, hint, loading, icon }: { label: string; value: ReactNode; hint?: string; loading?: boolean; icon?: ReactNode }) {
  return (
    <Card className="p-4">
      <div className="flex items-center justify-between">
        <p className="label-micro">{label}</p>
        <span className="text-text-faint">{icon}</span>
      </div>
      {loading ? <Skeleton className="mt-3 h-8 w-16" /> : <p className="tabular mt-2 text-display text-text">{value}</p>}
      {hint && <p className="mt-1 text-small text-text-faint">{hint}</p>}
    </Card>
  )
}