import { useParams } from 'react-router-dom'
import { PageHeader } from '@/components/PageHeader'
import { NotConnected } from '@/components/states'
import { Card } from '@/components/ui/card'

function Stub({ title, eyebrow, description, capability, milestone, endpoint, id }: { title: string; eyebrow: string; description: string; capability: string; milestone: string; endpoint: string; id?: string }) {
  return (
    <>
      <PageHeader title={title} eyebrow={eyebrow} description={description} />
      <Card>
        <NotConnected capability={capability} milestone={milestone} endpoint={endpoint}>
          {id ? <>Requested: <code className="font-mono text-text">{id}</code>. </> : null}
          No data is shown here until the real provider integration exists.
        </NotConnected>
      </Card>
    </>
  )
}

export const Experiments = () => <Stub title="Experiments" eyebrow="Control" description="Treatment and control comparison for a release." capability="Experiments" milestone="M4" endpoint="GET /api/v1/experiments" />
export const ExperimentDetail = () => { const { experimentId } = useParams(); return <Stub title="Experiment" eyebrow="Control" description="Variant results with sample sufficiency." capability="Experiment detail" milestone="M4" endpoint="GET /api/v1/experiments/{id}" id={experimentId} /> }
export const Memory = () => <Stub title="Release memory" eyebrow="Learn" description="Similar past releases and what happened." capability="Release memory" milestone="M7" endpoint="GET /api/v1/memory/similar" />
