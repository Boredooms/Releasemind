import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { useApi } from '@/lib/api'
import { useOrgReady } from '@/lib/queries'
import type { Check, DecisionResult } from '@/lib/types'
import type { WindowPoint } from '@/components/TelemetryChart'
import { useUi } from '@/stores/ui'

export type Range = 'stage' | '30m' | '1h' | '6h' | 'all'
export interface TelemetryWindow {
  stage_id: string
  window_start: string
  window_end: string
  count_total: number
  count_success: number
  error_rate: number | null
  payment_failure_rate: number | null
  p50_latency_ms: number | null
  p95_latency_ms: number | null
  p99_latency_ms: number | null
  treatment_count: number
  control_count: number
  unique_identities: number | null
  sufficient: boolean
  decision: DecisionResult | null
  unknown: boolean
  reason: string | null
  source: string
  checks: Check[] | null
}
export interface ReleaseTelemetry {
  release_id: string
  stage_id: string | null
  range: Range
  window_seconds: number
  windows: TelemetryWindow[]
  thresholds: { max_payment_failure_rate?: number; max_error_rate?: number; max_p95_latency_ms?: number; minimum_sample_count?: number }
}
export interface ReleaseHealth {
  release_id: string
  stage: number | null
  exposure: number | null
  health: 'healthy' | 'critical' | 'unknown'
  checks_passed: number
  checks_total: number
  last_window_end: string | null
  stale: boolean
  source: string | null
  reason: string | null
}
export interface SystemStatus {
  status: 'ok' | 'degraded' | 'down'
  database: 'ok' | 'unreachable'
  redis: 'ok' | 'unreachable' | 'not_configured'
  outbox: { pending: number; oldest_pending_seconds: number | null; dead_letters: number } | null
  ai: 'configured' | 'not_configured'
  environment: 'local' | 'deployed'
  checked_at: string
}

export function useReleaseTelemetry(id: string, range: Range) {
  const api = useApi()
  const org = useUi((s) => s.activeOrgId)
  const ready = useOrgReady()
  return useQuery({
    queryKey: ['telemetry', org, id, range],
    queryFn: () => api.get<ReleaseTelemetry>(`/releases/${id}/telemetry?range=${range}`),
    enabled: ready && !!id,
    refetchInterval: 15_000,
  })
}
export function useReleaseHealth(id: string) {
  const api = useApi()
  const org = useUi((s) => s.activeOrgId)
  const ready = useOrgReady()
  return useQuery({ queryKey: ['health', org, id], queryFn: () => api.get<ReleaseHealth>(`/releases/${id}/health`), enabled: ready && !!id, refetchInterval: 15_000 })
}
export function useSystemStatus() {
  const api = useApi()
  return useQuery({ queryKey: ['system-status'], queryFn: () => api.get<SystemStatus>('/system-status'), refetchInterval: 20_000 })
}
export function useSynthetic(projectId: string) {
  const api = useApi()
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (b: { release_id: string; profile: 'healthy' | 'regression' }) =>
      api.post<{ accepted: number; rejected: number; duplicates: number; source: string }>(`/projects/${projectId}/synthetic-telemetry`, b),
    onSuccess: () => {
      for (const k of ['telemetry', 'health', 'decisions', 'release']) qc.invalidateQueries({ queryKey: [k] })
    },
  })
}

type Metric = 'payment_failure_rate' | 'error_rate' | 'p95_latency_ms'

/**
 * One point per window slot, oldest first. A slot with no stored window, an insufficient window or an
 * unknown decision is null: a gap is drawn as unknown, never as zero.
 */
export function seriesFromWindows(windows: TelemetryWindow[], metric: Metric, windowSeconds: number): WindowPoint[] {
  const sorted = [...windows].sort((a, b) => a.window_start.localeCompare(b.window_start))
  const out: WindowPoint[] = []
  const step = Math.max(1, windowSeconds) * 1000
  const label = (ms: number) => new Date(ms).toLocaleTimeString('en', { hour: '2-digit', minute: '2-digit' })
  sorted.forEach((w, i) => {
    if (i > 0) {
      // Missing slots between two stored windows (no events at all, or the engine was down).
      let t = Date.parse(sorted[i - 1].window_end)
      const start = Date.parse(w.window_start)
      while (start - t >= step && out.length < 2000) {
        out.push({ t: label(t + step), value: null, sufficient: false })
        t += step
      }
    }
    const v = w[metric]
    const known = w.sufficient && !w.unknown && v != null
    out.push({ t: label(Date.parse(w.window_end)), value: known ? v : null, sufficient: w.sufficient })
  })
  return out
}

/** Stage percentage for a window, by stage id. Unknown stage ids render as a dash. */
export function stageLabel(stageId: string, stages: { id: string; percentage: number }[]): string {
  const s = stages.find((x) => x.id === stageId)
  return s ? `${s.percentage}%` : '—'
}
