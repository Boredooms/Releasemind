import { Link } from 'react-router-dom'
import { PageHeader } from '@/components/PageHeader'
import { QueryBoundary } from '@/components/QueryBoundary'
import { DecisionBadge } from '@/components/status'
import { EmptyState } from '@/components/states'
import { Card } from '@/components/ui/card'
import { Table, Td, Th, Tr } from '@/components/ui/table'
import { relativeTime } from '@/lib/format'
import { useDecisions } from '@/lib/queries'

export function Decisions() {
  const q = useDecisions()
  return (
    <>
      <PageHeader title="Decisions" eyebrow="Operate" description="Deterministic guardrail results per closed window. Unknown means there was not enough evidence, and it never advances a stage." />
      <Card>
        <QueryBoundary query={q} empty={<EmptyState title="No decisions yet">A decision is written when a telemetry window closes for an active stage.</EmptyState>}>
          {(items) => (
            <Table>
              <thead><tr><Th>Release</Th><Th>Result</Th><Th>Samples</Th><Th>Source</Th><Th>Evaluated</Th></tr></thead>
              <tbody>
                {items.map((d) => (
                  <Tr key={d.id}>
                    <Td><Link className="font-medium hover:underline" to={`/app/releases/${d.release_id}?tab=evidence`}>{d.release_name}</Link></Td>
                    <Td><DecisionBadge result={d.result} /></Td>
                    <Td className="tabular">{d.sample_count}{!d.sufficient && <span className="ml-2 text-small text-warning">insufficient</span>}</Td>
                    <Td className="text-text-muted">{d.telemetry_source}</Td>
                    <Td className="text-text-muted">{relativeTime(d.evaluated_at)}</Td>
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
