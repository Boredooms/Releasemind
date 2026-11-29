import { useSearchParams } from 'react-router-dom'
import { useProjects } from '@/lib/queries'

/** Selected project lives in the URL (?project=) so a view can be shared; defaults to the first project. */
export function useProjectChoice() {
  const projects = useProjects()
  const [params, setParams] = useSearchParams()
  const wanted = params.get('project')
  const list = projects.data ?? []
  const project = list.find((p) => p.id === wanted) ?? list[0] ?? null
  const choose = (id: string) => {
    const next = new URLSearchParams(params)
    next.set('project', id)
    setParams(next, { replace: true })
  }
  return { projects, project, choose }
}

export function ProjectSelect({ value, options, onChange }: { value: string; options: { id: string; name: string }[]; onChange: (id: string) => void }) {
  return (
    <div className="flex items-center gap-2">
      <label htmlFor="project-select" className="text-small text-text-muted">Project</label>
      <select id="project-select" className="h-8 rounded-md border border-border-strong bg-surface-raised px-2 text-body text-text" value={value} onChange={(e) => onChange(e.target.value)}>
        {options.map((p) => <option key={p.id} value={p.id}>{p.name}</option>)}
      </select>
    </div>
  )
}
