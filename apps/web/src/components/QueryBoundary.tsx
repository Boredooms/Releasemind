import type { UseQueryResult } from '@tanstack/react-query'
import type { ReactNode } from 'react'
import { EmptyState, ErrorState, LoadingState } from '@/components/states'

interface Props<T> {
  query: UseQueryResult<T>
  isEmpty?: (d: T) => boolean
  empty?: ReactNode
  rows?: number
  children: (d: T) => ReactNode
}

/** Every data surface goes through here so loading, error and empty are never forgotten. */
export function QueryBoundary<T>({ query, isEmpty, empty, rows, children }: Props<T>) {
  if (query.isPending) return <LoadingState rows={rows} />
  if (query.isError) return <ErrorState error={query.error} onRetry={() => query.refetch()} />
  const d = query.data
  if (isEmpty?.(d) || (Array.isArray(d) && d.length === 0 && isEmpty === undefined)) {
    return <>{empty ?? <EmptyState title="Nothing here yet" />}</>
  }
  return <>{children(d)}</>
}