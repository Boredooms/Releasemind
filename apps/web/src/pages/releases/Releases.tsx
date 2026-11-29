import { Link, useSearchParams } from 'react-router-dom'
import { Plus, Search } from 'lucide-react'
import { PageHeader } from '@/components/PageHeader'
import { QueryBoundary } from '@/components/QueryBoundary'
import { EmptyState } from '@/components/states'
import { StatusBadge } from '@/components/status'
import { Button } from '@/components/ui/button'
import { Card } from '@/components/ui/card'
import { Input, Select } from '@/components/ui/input'
import { Table, Td, Th, Tr } from '@/components/ui/table'
import { humanize, relativeTime } from '@/lib/format'
import { useProjects, useReleases } from '@/lib/queries'

const STATUSES = ['draft', 'analyzing', 'ready', 'running', 'awaiting_approval', 'paused', 'rolling_back', 'rolled_back', 'completed', 'cancelled', 'failed']

export function Releases() {
  const [params, setParams] = useSearchParams()
  const status = params.get('status') ?? ''
  const q = (params.get('q') ?? '').toLowerCase()
  const releases = useReleases()
  const projects = useProjects()
  const projectName = (id: string) => projects.data?.find((p) => p.id === id)?.name ?? id.slice(0, 8)
  const set = (k: string, v: string) => {
    const n = new URLSearchParams(params)
    if (v) n.set(k, v)
    else n.delete(k)
    setParams(n, { replace: true })
  }
  return (
    <>
      <PageHeader
        title="Releases"
        eyebrow="Operate"
        description="Filters live in the URL, so a filtered view can be shared."
        actions={<Button asChild variant="primary"><Link to="/app/releases/new"><Plus className="size-4" aria-hidden /> New release</Link></Button>}
      />
      <div className="mb-4 flex flex-wrap gap-3">
        <div className="relative w-64">
          <Search className="pointer-events-none absolute left-2.5 top-2.5 size-3.5 text-text-faint" aria-hidden />
          <Input aria-label="Search releases" placeholder="Search by name" className="pl-8" defaultValue={params.get('q') ?? ''} onChange={(e) => set('q', e.target.value)} />
        </div>
        <Select aria-label="Filter by status" className="w-48" value={status} onChange={(e) => set('status', e.target.value)}>
          <option value="">All statuses</option>
          {STATUSES.map((s) => <option key={s} value={s}>{humanize(s)}</option>)}
        </Select>
      </div>
      <Card>
        <QueryBoundary
          query={releases}
          isEmpty={(d) => d.length === 0}
          empty={<EmptyState title="No releases yet" action={<Button asChild variant="primary"><Link to="/app/releases/new">New release</Link></Button>}>Releases appear here with their verified exposure.</EmptyState>}
        >
          {(items) => {
            const rows = items.filter((r) => (!status || r.status === status) && (!q || r.name.toLowerCase().includes(q)))
            if (rows.length === 0) return <EmptyState title="No releases match these filters" action={<Button onClick={() => setParams({}, { replace: true })}>Clear filters</Button>} />
            return (
              <Table>
                <thead><tr><Th>Release</Th><Th>Project</Th><Th>Status</Th><Th>Verified exposure</Th><Th>Target</Th><Th>Created</Th></tr></thead>
                <tbody>
                  {rows.map((r) => (
                    <Tr key={r.id}>
                      <Td>
                        <Link to={`/app/releases/${r.id}`} className="font-medium text-text hover:underline">{r.name}</Link>
                        <p className="text-small text-text-faint">{r.environment}</p>
                      </Td>
                      <Td className="text-text-muted">{projectName(r.project_id)}</Td>
                      <Td><StatusBadge status={r.status} /></Td>
                      <Td className="tabular">{r.current_percentage == null ? '—' : `${r.current_percentage}%`}</Td>
                      <Td className="tabular text-text-muted">{r.target_percentage == null ? '—' : `${r.target_percentage}%`}</Td>
                      <Td className="text-text-muted">{relativeTime(r.created_at)}</Td>
                    </Tr>
                  ))}
                </tbody>
              </Table>
            )
          }}
        </QueryBoundary>
      </Card>
    </>
  )
}
