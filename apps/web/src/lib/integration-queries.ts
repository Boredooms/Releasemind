import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { useApi } from '@/lib/api'
import { useOrgReady } from '@/lib/queries'
import { useUi } from '@/stores/ui'

export interface IntegrationView {
  id: string
  provider: string
  project_id: string | null
  status: string
  external_project_id: string | null
  external_environment: string | null
  credential_prefix: string | null
  last_checked_at: string | null
  last_error_class: string | null
  metadata: Record<string, unknown>
}
export interface FlagsmithStatus { connected: boolean; integration: IntegrationView | null }
export interface FlagsmithTest {
  ok: boolean; status: string; flagsmith_project?: string; environment?: string; environment_found?: boolean
  features?: number; segments?: number; error_class?: string; checked_at: string
}
export interface Inventory {
  environment: string
  features: { id: number; name: string; default_enabled: boolean }[]
  segments: { id: number; name: string; split_percentage: number | null }[]
}
export interface GithubStatus {
  configured: boolean
  missing?: string[]
  app?: { slug: string; name: string; id?: number }
  repository: string | null
  installed: boolean
  reason?: string
  installation?: { id: number; account: string; repository_selection: string; events: string[]; permissions: Record<string, string> }
  integration?: IntegrationView | null
}
export interface PullItem {
  number: number; title: string; state: string; author: string; head_sha: string; branch: string; url: string; updated_at: string
  ci_status: string
  checks: { name: string; status: string; conclusion: string | null; url: string }[]
  workflow_runs: { name: string; status: string; conclusion: string | null; url: string }[]
}
export interface ReleaseChange {
  id: string; pr_number: number | null; title: string | null; author: string | null; commit_sha: string; pr_state: string | null; pr_url: string | null
  base_branch: string | null; ci_status: string | null; files_changed: number | null; additions: number | null; deletions: number | null
  checks: { name: string; status: string; conclusion: string | null; url: string }[] | null; updated_at: string | null
}

function useScoped<T>(key: unknown[], path: string, enabled: boolean, refetchInterval?: number) {
  const api = useApi()
  const org = useUi((s) => s.activeOrgId)
  const ready = useOrgReady()
  return useQuery({ queryKey: [...key, org], queryFn: () => api.get<T>(path), enabled: ready && enabled, refetchInterval, retry: false })
}

export const useFlagsmithStatus = (projectId: string | null) =>
  useScoped<FlagsmithStatus>(['flagsmith-status', projectId], `/integrations/flagsmith?project_id=${projectId}`, !!projectId)
export const useInventory = (projectId: string | null, enabled: boolean) =>
  useScoped<Inventory>(['flagsmith-inventory', projectId], `/integrations/flagsmith/inventory?project_id=${projectId}`, !!projectId && enabled)
export const useGithubStatus = (projectId: string | null) =>
  useScoped<GithubStatus>(['github-status', projectId], `/integrations/github/status?project_id=${projectId}`, !!projectId)
export const usePulls = (projectId: string | null, enabled: boolean) =>
  useScoped<{ repository: string; items: PullItem[] }>(['github-pulls', projectId], `/integrations/github/pulls?project_id=${projectId}`, !!projectId && enabled)
export const useReleaseChanges = (releaseId: string) =>
  useScoped<{ items: ReleaseChange[] }>(['release-changes', releaseId], `/releases/${releaseId}/changes`, !!releaseId, 20_000)

function useInvalidator() {
  const qc = useQueryClient()
  return (...keys: string[]) => keys.forEach((k) => qc.invalidateQueries({ queryKey: [k] }))
}

export function useConnectFlagsmith() {
  const api = useApi()
  const inv = useInvalidator()
  return useMutation({
    mutationFn: (b: { project_id: string; token: string; environment: string; flagsmith_project_id?: number }) =>
      api.post<{ integration: IntegrationView; environments: string[] }>('/integrations/flagsmith', b),
    onSuccess: () => inv('flagsmith-status', 'flagsmith-inventory', 'integrations', 'projects', 'audit'),
  })
}
export function useTestFlagsmith() {
  const api = useApi()
  const inv = useInvalidator()
  return useMutation({
    mutationFn: (projectId: string) => api.post<FlagsmithTest>('/integrations/flagsmith/test', { project_id: projectId }),
    onSuccess: () => inv('flagsmith-status', 'integrations'),
  })
}
export function useProvision(projectId: string) {
  const api = useApi()
  const inv = useInvalidator()
  return useMutation({
    mutationFn: (b: { feature_key: string; segment_key: string; initial_percentage: number }) =>
      api.post<{ verified: boolean; feature: { id: number; created: boolean; key: string }; segment: { id: number; created: boolean; key: string; split_percentage: number | null }; override: { created: boolean; enabled: boolean }; environment: string }>(`/projects/${projectId}/flagsmith/provision`, b),
    onSuccess: () => inv('flagsmith-inventory', 'audit'),
  })
}
export function useDisconnect() {
  const api = useApi()
  const inv = useInvalidator()
  return useMutation({
    mutationFn: (integrationId: string) => api.del<{ disconnected: boolean; paused_releases: number }>(`/integrations/${integrationId}`),
    onSuccess: () => inv('flagsmith-status', 'flagsmith-inventory', 'integrations', 'releases', 'audit'),
  })
}
export function useSetMapping(projectId: string) {
  const api = useApi()
  const inv = useInvalidator()
  return useMutation({
    mutationFn: (b: { flagsmith_project_id?: number | null; flagsmith_environment?: string | null; business_metric?: string | null }) =>
      api.put<{ settings: Record<string, unknown> }>(`/projects/${projectId}/mapping`, b),
    onSuccess: () => inv('projects', 'flagsmith-status', 'audit'),
  })
}
export function useSetRepository(projectId: string) {
  const api = useApi()
  const inv = useInvalidator()
  return useMutation({
    mutationFn: (repository_full_name: string | null) => api.put<{ repository_full_name: string | null }>(`/projects/${projectId}/repository`, { repository_full_name }),
    onSuccess: () => inv('projects', 'github-status', 'github-pulls', 'audit'),
  })
}
export function useEnrich() {
  const api = useApi()
  const inv = useInvalidator()
  return useMutation({
    mutationFn: (b: { project_id: string; release_id: string; pull_number: number }) => api.post<unknown>('/integrations/github/enrich', b),
    onSuccess: () => inv('release-changes', 'audit'),
  })
}

export interface RepoItem { full_name: string; private: boolean; default_branch: string; html_url: string; pushed_at: string | null; installation_id: number; account: string }
/** Repositories the GitHub App can see across its installations. */
export function useRepositories(enabled: boolean) {
  const api = useApi()
  const org = useUi((s) => s.activeOrgId)
  const ready = useOrgReady()
  return useQuery({
    queryKey: ['github-repositories', org],
    queryFn: () => api.get<{ app: { slug: string; name: string; html_url: string }; items: RepoItem[] }>('/integrations/github/repositories'),
    enabled: ready && enabled,
    retry: false,
  })
}
export interface Insight {
  insight: string; ai_generated: true; advisory_only: true; model: string; generated_at: string; based_on_decisions: number
  usage: { prompt_tokens: number; completion_tokens: number; total_tokens: number; latency_ms: number }
}
/** Advisory AI summary of a release (NVIDIA). Never authorises anything. */
export function useInsight(releaseId: string) {
  const api = useApi()
  return useMutation({ mutationFn: () => api.post<Insight>(`/releases/${releaseId}/insights`, {}) })
}