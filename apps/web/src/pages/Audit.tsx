import { PageHeader } from '@/components/PageHeader'
import { QueryBoundary } from '@/components/QueryBoundary'
import { EmptyState } from '@/components/states'
import { Badge } from '@/components/ui/badge'
import { Card } from '@/components/ui/card'
import { Table, Td, Th, Tr } from '@/components/ui/table'
import { absoluteTime, humanize } from '@/lib/format'
import { useAudit } from '@/lib/queries'

export function Audit() {
  const q = useAudit()
  return (
    <>
      <PageHeader title="Audit log" eyebrow="Learn" description="Append-only. Every state change is written in the same transaction as the change itself." />
      <Card>
        <QueryBoundary query={q} empty={<EmptyState title="No audit entries yet" />}>
          {(items) => (
            <Table>
              <thead><tr><Th>When</Th><Th>Action</Th><Th>Actor</Th><Th>Subject</Th><Th>Result</Th></tr></thead>
              <tbody>
                {items.map((a) => (
                  <Tr key={a.id}>
                    <Td className="whitespace-nowrap text-text-muted"><time dateTime={a.occurred_at}>{absoluteTime(a.occurred_at)}</time></Td>
                    <Td className="font-mono text-small">{a.action}</Td>
                    <Td className="text-text-muted">{a.actor_label ?? humanize(a.actor_type)}</Td>
                    <Td className="text-text-muted">{humanize(a.subject_type)}</Td>
                    <Td><Badge tone={a.result === 'success' ? 'neutral' : 'danger'}>{a.result}</Badge></Td>
                  </Tr>
                ))}
              </tbody>
            </Table>
          )}
        </QueryBoundary>
      </Card>
    </>
  )
}
