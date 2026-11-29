import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { useApi } from '@/lib/api'
import { useOrgReady } from '@/lib/queries'
import { useUi } from '@/stores/ui'

export interface ApiKeyRow {
  id: string
  project_id: string
  name: string
  prefix: string
  scopes: string[]
  created_at: string
  last_used_at: string | null
  revoked_at: string | null
}
export interface CreatedApiKey {
  key: ApiKeyRow
  secret: string
  shown_once: boolean
}

export function useApiKeys(projectId: string | null) {
  const api = useApi()
  const org = useUi((s) => s.activeOrgId)
  const ready = useOrgReady()
  return useQuery({
    queryKey: ['api-keys', org, projectId],
    queryFn: async () => (await api.get<{ items: ApiKeyRow[] }>(`/projects/${projectId}/api-keys`)).items,
    enabled: ready && !!projectId,
  })
}
export function useCreateApiKey(projectId: string) {
  const api = useApi()
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (name: string) => api.post<CreatedApiKey>(`/projects/${projectId}/api-keys`, { name }),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['api-keys'] })
      qc.invalidateQueries({ queryKey: ['audit'] })
    },
  })
}
export function useRevokeApiKey(projectId: string) {
  const api = useApi()
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (keyId: string) => api.del<{ revoked: boolean; changed: boolean }>(`/projects/${projectId}/api-keys/${keyId}`),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['api-keys'] })
      qc.invalidateQueries({ queryKey: ['audit'] })
    },
  })
}
