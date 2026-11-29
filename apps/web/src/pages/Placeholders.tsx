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

export const Flagsmith = () => <Stub title="Flagsmith control center" eyebrow="Control" description="Feature inventory, segments and rollout state mirrored from Flagsmith." capability="Flagsmith" milestone="M3" endpoint="GET /api/v1/projects/{id}/flags" />
export const Features = () => <Stub title="Features" eyebrow="Flagsmith" description="Features visible to the connected Flagsmith project." capability="Feature inventory" milestone="M3" endpoint="GET /api/v1/projects/{id}/flags" />
export const FeatureDetail = () => { const { featureKey } = useParams(); return <Stub title="Feature" eyebrow="Flagsmith" description="State, overrides and linked releases." capability="Feature detail" milestone="M3" endpoint="GET /api/v1/projects/{id}/flags" id={featureKey} /> }
export const Segments = () => <Stub title="Segments" eyebrow="Flagsmith" description="Targeting segments used by rollouts." capability="Segments" milestone="M3" endpoint="GET /api/v1/projects/{id}/segments" />
export const SegmentDetail = () => { const { segmentId } = useParams(); return <Stub title="Segment" eyebrow="Flagsmith" description="Rules and percentage allocation." capability="Segment detail" milestone="M3" endpoint="GET /api/v1/projects/{id}/segments" id={segmentId} /> }
export const RolloutConfig = () => { const { releaseId } = useParams(); return <Stub title="Rollout configuration" eyebrow="Flagsmith" description="Provider-side state for each stage, with verification read-backs." capability="Provider rollout state" milestone="M3" endpoint="POST /api/v1/releases/{id}/verify-flags" id={releaseId} /> }
export const Experiments = () => <Stub title="Experiments" eyebrow="Control" description="Treatment and control comparison for a release." capability="Experiments" milestone="M4" endpoint="GET /api/v1/experiments" />
export const ExperimentDetail = () => { const { experimentId } = useParams(); return <Stub title="Experiment" eyebrow="Control" description="Variant results with sample sufficiency." capability="Experiment detail" milestone="M4" endpoint="GET /api/v1/experiments/{id}" id={experimentId} /> }
export const Autopsy = () => { const { releaseId } = useParams(); return <Stub title="Release autopsy" eyebrow="Learn" description="Structured post-incident report. Expired telemetry is stated, not hidden." capability="Autopsy" milestone="M7" endpoint="GET /api/v1/releases/{id}/autopsy" id={releaseId} /> }
export const Memory = () => <Stub title="Release memory" eyebrow="Learn" description="Similar past releases and what happened." capability="Release memory" milestone="M7" endpoint="GET /api/v1/memory/similar" />
