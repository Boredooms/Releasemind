import { Link, useParams } from 'react-router-dom'
import { PageHeader } from '@/components/PageHeader'
import { QueryBoundary } from '@/components/QueryBoundary'
import { SeverityBadge } from '@/components/status'
import { EmptyState } from '@/components/states'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardBody } from '@/components/ui/card'
import { Table, Td, Th, Tr } from '@/components/ui/table'
import { absoluteTime, humanize, relativeTime } from '@/lib/format'
import { useIncidents } from '@/lib/queries'

export function Incidents() {
  const q = useIncidents()
  return (
    <>
      <PageHeader title="Incidents" eyebrow="Learn" description="Opened automatically when a guardrail blocks a stage, verification fails or drift is detected." />
      <Card>
        <QueryBoundary query={q} empty={<EmptyState title="No incidents">Nothing has blocked a rollout.</EmptyState>}>
          {(items) => (
            <Table>
              <thead><tr><Th>Incident</Th><Th>Severity</Th><Th>Status</Th><Th>Trigger</Th><Th>Opened</Th></tr></thead>
              <tbody>
                {items.map((i) => (
                  <Tr key={i.id}>
                    <Td><Link className="font-medium hover:underline" to={`/app/incidents/${i.id}`}>{i.title}</Link></Td>
                    <Td><SeverityBadge severity={i.severity} /></Td>
                    <Td><Badge>{humanize(i.status)}</Badge></Td>
                    <Td className="text-text-muted">{humanize(i.trigger)}</Td>
                    <Td className="text-text-muted">{relativeTime(i.opened_at)}</Td>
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

export function IncidentDetail() {
  const { incidentId = '' } = useParams()
  const q = useIncidents()
  return (
    <QueryBoundary query={q} isEmpty={(d) => !d.some((i) => i.id === incidentId)} empty={<EmptyState title="Incident not found" />}>
      {(items) => {
        const i = items.find((x) => x.id === incidentId)!
        return (
          <>
            <PageHeader title={i.title} eyebrow="Incident" actions={<SeverityBadge severity={i.severity} />} />
            <Card>
              <CardBody>
                <dl className="grid gap-5 sm:grid-cols-2 lg:grid-cols-4">
                  <div><dt className="label-micro">Status</dt><dd className="mt-1">{humanize(i.status)}</dd></div>
                  <div><dt className="label-micro">Trigger</dt><dd className="mt-1">{humanize(i.trigger)}{i.trigger_check ? ` · ${humanize(i.trigger_check)}` : ''}</dd></div>
                  <div><dt className="label-micro">Observed vs limit</dt><dd className="tabular mt-1">{i.observed_value ?? 'unknown'} / {i.threshold_value ?? '—'}</dd></div>
                  <div><dt className="label-micro">Exposure at trigger</dt><dd className="tabular mt-1">{i.exposure_at_trigger == null ? '—' : `${i.exposure_at_trigger}%`}</dd></div>
                  <div><dt className="label-micro">Opened</dt><dd className="mt-1">{absoluteTime(i.opened_at)}</dd></div>
                </dl>
                {i.summary && <p className="mt-4 text-body text-text-muted">{i.summary}</p>}
                {i.release_id && (
                  <div className="mt-5 flex gap-2">
                    <Button asChild variant="ghost"><Link to={`/app/releases/${i.release_id}`}>Open release</Link></Button>
                    <Button asChild variant="ghost"><Link to={`/app/autopsy/${i.release_id}`}>Autopsy</Link></Button>
                  </div>
                )}
              </CardBody>
            </Card>
          </>
        )
      }}
    </QueryBoundary>
  )
}
