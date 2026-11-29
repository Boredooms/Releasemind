import {
  Activity, BookOpen, Building2, FlaskConical, FolderGit2, Gauge, GitPullRequest, History, KeyRound, Layers, Plug, ScrollText, Settings,
  ShieldAlert, ShieldCheck, Siren, Users, Flag, Scale, HeartPulse, type LucideIcon,
} from 'lucide-react'

export interface NavItem { to: string; label: string; icon: LucideIcon; permission?: string; end?: boolean }
export interface NavGroup { label: string; items: NavItem[] }

export const NAV: NavGroup[] = [
  {
    label: 'Operate',
    items: [
      { to: '/app', label: 'Command Center', icon: Gauge, end: true },
      { to: '/app/releases', label: 'Releases', icon: GitPullRequest, permission: 'release:read' },
      { to: '/app/approvals', label: 'Approvals', icon: ShieldCheck, permission: 'release:read' },
      { to: '/app/observatory', label: 'Observatory', icon: Activity, permission: 'release:read' },
      { to: '/app/decisions', label: 'Decisions', icon: Scale, permission: 'release:read' },
    ],
  },
  {
    label: 'Control',
    items: [
      { to: '/app/flagsmith', label: 'Flagsmith', icon: Flag, permission: 'project:read' },
      { to: '/app/experiments', label: 'Experiments', icon: FlaskConical, permission: 'release:read' },
      { to: '/app/projects', label: 'Projects', icon: FolderGit2, permission: 'project:read' },
    ],
  },
  {
    label: 'Learn',
    items: [
      { to: '/app/incidents', label: 'Incidents', icon: Siren, permission: 'release:read' },
      { to: '/app/memory', label: 'Release memory', icon: BookOpen, permission: 'release:read' },
      { to: '/app/audit', label: 'Audit', icon: ScrollText, permission: 'audit:read' },
    ],
  },
  {
    label: 'Admin',
    items: [
      { to: '/app/integrations', label: 'Integrations', icon: Plug, permission: 'integration:manage' },
      { to: '/app/team', label: 'Team', icon: Users, permission: 'org:read' },
      { to: '/app/settings/api-keys', label: 'API keys', icon: KeyRound, permission: 'apikey:manage' },
      { to: '/app/organizations', label: 'Organisations', icon: Building2 },
      { to: '/app/system', label: 'System status', icon: HeartPulse },
      { to: '/app/settings', label: 'Settings', icon: Settings, end: true },
    ],
  },
]

export const ICONS = { Layers, History, ShieldAlert }