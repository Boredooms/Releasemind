import type { HTMLAttributes, TdHTMLAttributes, ThHTMLAttributes } from 'react'
import { cn } from '@/lib/utils'

export function Table({ className, ...p }: HTMLAttributes<HTMLTableElement>) {
  return (
    <div className="overflow-x-auto">
      <table className={cn('w-full border-collapse text-left text-body', className)} {...p} />
    </div>
  )
}
/** Column labels are sentence case and quiet; the data carries the weight. */
export function Th({ className, ...p }: ThHTMLAttributes<HTMLTableCellElement>) {
  return <th scope="col" className={cn('h-9 border-b border-border px-5 text-small font-medium text-text-faint', className)} {...p} />
}
export function Td({ className, ...p }: TdHTMLAttributes<HTMLTableCellElement>) {
  return <td className={cn('border-b border-border px-5 py-3 align-middle', className)} {...p} />
}
export function Tr({ className, ...p }: HTMLAttributes<HTMLTableRowElement>) {
  return <tr className={cn('transition-colors duration-150 ease-out last:[&>td]:border-b-0 hover:bg-[oklch(1_0_0/0.025)]', className)} {...p} />
}
