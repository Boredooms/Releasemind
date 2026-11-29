import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { useApi } from '@/lib/api'
import { useUi } from '@/stores/ui'
import type {
  Approval, AuditEntry, Dashboard, Decision, Incident, Integration, Me, Project, Release, ReleaseSummary, TimelineEntry,
} from '@/lib/types'

interface Items<T> { items: T[] }

function useOrgKey() {
  return useUi((s) => s.activeOrgId)
}

export function useMe() {
  const api = useApi()
  return useQuery({ queryKey: ['me'], queryFn: () => api.get<Me>('/me'), staleTime: 60_000 })
}

/** True only when /me has loaded and the active organisation is one the user belongs to. Org-scoped calls wait for it. */
export function useOrgReady(): boolean {
  const org = useOrgKey()
  const me = useMe()
  return !!org && !!me.data?.organizations.some((o) => o.id === org)
}
function useList<T>(key: string, path: string, enabled = true) {
  const api = useApi()
  const org = useOrgKey()
  const ready = useOrgReady()
  return useQuery({ queryKey: [key, org], queryFn: async () => (await api.get<Items<T>>(path)).items, enabled: enabled && ready })
}

export const useProjects = () => useList<Project>('projects', '/projects')
export const useReleases = () => useList<ReleaseSummary>('releases', '/releases')
export const useApprovals = () => useList<Approval>('approvals', '/approvals')
export const useDecisions = () => useList<Decision>('decisions', '/decisions')
export const useIncidents = () => useList<Incident>('incidents', '/incidents')
export const useAudit = (enabled = true) => useList<AuditEntry>('audit', '/audit-logs', enabled)
export const useIntegrations = (enabled = true) => useList<Integration>('integrations', '/integrations', enabled)

export function useDashboard() {
  const api = useApi()
  const org = useOrgKey()
  const ready = useOrgReady()
  return useQuery({ queryKey: ['dashboard', org], queryFn: () => api.get<Dashboard>('/dashboard'), refetchInterval: 15_000, enabled: ready })
}

export function useRelease(id: string) {
  const api = useApi()
  const org = useOrgKey()
  const ready = useOrgReady()
  return useQuery({ queryKey: ['release', org, id], queryFn: () => api.get<Release>(`/releases/${id}`), refetchInterval: 10_000, enabled: ready && !!id })
}

export function useTimeline(id: string) {
  const api = useApi()
  const org = useOrgKey()
  const ready = useOrgReady()
  return useQuery({ queryKey: ['timeline', org, id], queryFn: async () => (await api.get<Items<TimelineEntry>>(`/releases/${id}/timeline`)).items, enabled: ready && !!id })
}

export function useReleaseCommand(id: string) {
  const api = useApi()
  const qc = useQueryClient()
  return useMutation({
    mutationFn: ({ action, reason }: { action: string; reason?: string }) => api.post(`/releases/${id}/${action}`, { reason }),
    onSuccess: () => {
      for (const k of ['release', 'timeline', 'releases', 'dashboard', 'approvals']) qc.invalidateQueries({ queryKey: [k] })
    },
  })
}

export function useDecideApproval() {
  const api = useApi()
  const qc = useQueryClient()
  return useMutation({
    mutationFn: ({ id, approve, reason }: { id: string; approve: boolean; reason?: string }) =>
      api.post(`/approvals/${id}/${approve ? 'approve' : 'reject'}`, { reason }),
    onSuccess: () => {
      for (const k of ['approvals', 'release', 'releases', 'dashboard', 'timeline']) qc.invalidateQueries({ queryKey: [k] })
    },
  })
}

export function useCreateProject() {
  const api = useApi()
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (b: { name: string; slug: string; repository_full_name?: string }) => api.post<Project>('/projects', b),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['projects'] }),
  })
}

export function useCreateOrg() {
  const api = useApi()
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (b: { name: string; slug: string }) => api.post<{ organization_id: string }>('/organizations', b),
    onSuccess: () => qc.invalidateQueries({ queryKey: ['me'] }),
  })
}

export function useCreateRelease() {
  const api = useApi()
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (b: unknown) => api.post<Release>('/releases', b),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['releases'] })
      qc.invalidateQueries({ queryKey: ['dashboard'] })
    },
  })
}