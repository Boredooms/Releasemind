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

export interface OrganizationDetail { id: string; name: string; slug: string; plan: string; settings: { allow_self_approval: boolean; approval_notification_emails: string[] }; created_at: string }
export function useOrganization(orgId: string | null) {
  const api = useApi()
  const ready = useOrgReady()
  return useQuery({ queryKey: ['organization', orgId], queryFn: () => api.get<OrganizationDetail>(`/organizations/${orgId}`), enabled: ready && !!orgId })
}
export function useUpdateOrganization(orgId: string) {
  const api = useApi()
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (b: { name?: string; settings?: { allow_self_approval?: boolean; approval_notification_emails?: string[] } }) => api.patch<OrganizationDetail>(`/organizations/${orgId}`, b),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['organization'] })
      qc.invalidateQueries({ queryKey: ['me'] })
      qc.invalidateQueries({ queryKey: ['audit'] })
    },
  })
}
export interface NotificationAttempt {
  id: string; template: string; recipient_hint: string | null; status: 'queued' | 'sent' | 'failed' | 'suppressed'
  delivery_status: string | null; attempts: number; error: string | null; attempted_at: string; delivery_checked_at: string | null
}
export function useApprovalNotifications(approvalId: string) {
  const api = useApi()
  const org = useUi((s) => s.activeOrgId)
  const ready = useOrgReady()
  return useQuery({
    queryKey: ['approval-notifications', org, approvalId],
    queryFn: async () => (await api.get<{ items: NotificationAttempt[] }>(`/approvals/${approvalId}/notifications`)).items,
    enabled: ready && !!approvalId,
    refetchInterval: 10_000,
  })
}