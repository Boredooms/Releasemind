import { Link } from 'react-router-dom'
import { ChevronRight } from 'lucide-react'
import { humanize } from '@/lib/format'

const LABELS: Record<string, string> = {
  app: 'Command Center', releases: 'Releases', flagsmith: 'Flagsmith', observatory: 'Observatory', decisions: 'Decisions',
  approvals: 'Approvals', experiments: 'Experiments', incidents: 'Incidents', autopsy: 'Autopsy', memory: 'Release memory',
  integrations: 'Integrations', team: 'Team', roles: 'Roles', 'api-keys': 'API keys', audit: 'Audit', settings: 'Settings', system: 'System status',
  profile: 'Profile', organizations: 'Organisations', projects: 'Projects', new: 'New', timeline: 'Timeline', features: 'Features',
  segments: 'Segments', rollout: 'Rollout', github: 'GitHub',
}
const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-/i

export function Breadcrumbs({ path }: { path: string }) {
  const parts = path.split('/').filter(Boolean)
  const crumbs = parts.map((p, i) => ({
    to: '/' + parts.slice(0, i + 1).join('/'),
    label: UUID.test(p) ? p.slice(0, 8) : (LABELS[p] ?? humanize(p)),
    mono: UUID.test(p),
  }))
  return (
    <nav aria-label="Breadcrumb" className="min-w-0">
      <ol className="flex items-center gap-1 text-small text-text-muted">
        {crumbs.map((c, i) => (
          <li key={c.to} className="flex items-center gap-1 truncate">
            {i > 0 && <ChevronRight className="size-3 text-text-faint" aria-hidden />}
            {i === crumbs.length - 1 ? (
              <span aria-current="page" className={c.mono ? 'font-mono text-text' : 'text-text'}>{c.label}</span>
            ) : (
              <Link to={c.to} className="hover:text-text">{c.label}</Link>
            )}
          </li>
        ))}
      </ol>
    </nav>
  )
}