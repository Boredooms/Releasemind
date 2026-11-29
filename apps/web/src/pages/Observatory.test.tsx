import { describe, expect, it } from 'vitest'
import { render, screen, within } from '@testing-library/react'
import { Route, Routes } from 'react-router-dom'
import { ObservatoryDetail, HealthPanel, SourceBadge } from '@/pages/Observatory'
import { seriesFromWindows, type TelemetryWindow } from '@/lib/telemetry'
import { renderWithApp, ME, type Call } from '@/test/render'

// Canonical demo windows: healthy 0.8 % / 280 ms, regression 2.4 % / 620 ms, 300 s windows.
const w = (start: string, o: Partial<TelemetryWindow> = {}): TelemetryWindow => ({
  stage_id: 's1', window_start: start, window_end: new Date(Date.parse(start) + 300_000).toISOString(),
  count_total: 1000, count_success: 992, error_rate: 0.8, payment_failure_rate: 0.8, p50_latency_ms: 120, p95_latency_ms: 280, p99_latency_ms: 400,
  treatment_count: 1000, control_count: 0, unique_identities: 900, sufficient: true, decision: 'pass', unknown: false, reason: null, source: 'application', checks: [], ...o,
})

describe('seriesFromWindows', () => {
  it('keeps observed values and turns insufficient or unknown windows into null, never zero', () => {
    const s = seriesFromWindows([
      w('2026-11-29T10:00:00Z'),
      w('2026-11-29T10:05:00Z', { sufficient: false, count_total: 12, payment_failure_rate: 0, decision: 'unknown', unknown: true }),
      w('2026-11-29T10:10:00Z', { payment_failure_rate: 2.4, decision: 'block' }),
    ], 'payment_failure_rate', 300)
    expect(s.map((p) => p.value)).toEqual([0.8, null, 2.4])
  })

  it('inserts null points for missing window slots between stored windows', () => {
    const s = seriesFromWindows([w('2026-11-29T10:00:00Z'), w('2026-11-29T10:15:00Z')], 'p95_latency_ms', 300)
    expect(s.map((p) => p.value)).toEqual([280, null, null, 280])
  })

  it('orders windows oldest first regardless of input order', () => {
    const s = seriesFromWindows([w('2026-11-29T10:05:00Z', { p95_latency_ms: 620 }), w('2026-11-29T10:00:00Z')], 'p95_latency_ms', 300)
    expect(s.map((p) => p.value)).toEqual([280, 620])
  })
})

describe('health and source display', () => {
  it('renders unknown distinctly and explains it is not healthy', () => {
    render(<HealthPanel h={{ release_id: 'r', stage: 1, exposure: 1, health: 'unknown', checks_passed: 0, checks_total: 0, last_window_end: null, stale: false, source: null, reason: 'no_decision_yet' }} />)
    expect(screen.getByTestId('health')).toHaveTextContent('unknown')
    expect(screen.getByText(/Unknown is not healthy/)).toBeInTheDocument()
  })
  it('flags a stale decision', () => {
    render(<HealthPanel h={{ release_id: 'r', stage: 1, exposure: 5, health: 'unknown', checks_passed: 3, checks_total: 3, last_window_end: '2026-11-29T09:00:00Z', stale: true, source: 'application', reason: null }} />)
    expect(screen.getByText('stale')).toBeInTheDocument()
  })
  it('labels synthetic evidence', () => {
    render(<SourceBadge source="synthetic" />)
    expect(screen.getByText('synthetic')).toBeInTheDocument()
  })
})

const RELEASE = {
  id: 'r1', project_id: 'p1', name: 'Payment Engine V2', environment: 'production', status: 'running', risk_level: null, current_percentage: 5, target_percentage: 100,
  version: 3, created_at: '2026-11-29T09:00:00Z', started_at: '2026-11-29T09:30:00Z', completed_at: null,
  stages: [{ id: 's1', position: 1, percentage: 5, status: 'active', requires_approval: false, window_closes_at: null }], current_stage_id: 's1', flags: [],
  policy_snapshot: { max_payment_failure_rate: 1.5 }, policy_snapshot_hash: 'h', window_seconds: 300, kill_switch_active: false, available_actions: [],
}
function handler(windows: TelemetryWindow[], environment = 'deployed') {
  return (c: Call) => {
    if (c.path === '/me') return { body: ME }
    if (c.path === '/releases/r1') return { body: RELEASE }
    if (c.path.startsWith('/releases/r1/telemetry')) return { body: { release_id: 'r1', stage_id: 's1', range: 'all', window_seconds: 300, windows, thresholds: { max_payment_failure_rate: 1.5, max_error_rate: 2, max_p95_latency_ms: 500, minimum_sample_count: 100 } } }
    if (c.path === '/releases/r1/health') return { body: { release_id: 'r1', stage: 1, exposure: 5, health: windows.at(-1)?.decision === 'block' ? 'critical' : 'healthy', checks_passed: 3, checks_total: 4, last_window_end: windows.at(-1)?.window_end ?? null, stale: false, source: 'application', reason: null } }
    if (c.path === '/system-status') return { body: { status: 'ok', database: 'ok', redis: 'ok', outbox: null, ai: 'configured', environment, checked_at: '' } }
  }
}
const page = (h: ReturnType<typeof handler>) =>
  renderWithApp(<Routes><Route path="/app/observatory/:releaseId" element={<ObservatoryDetail />} /></Routes>, { handler: h, route: '/app/observatory/r1' })

describe('ObservatoryDetail', () => {
  it('shows an honest unknown state when no window has closed', async () => {
    page(handler([]))
    expect(await screen.findByText('No closed windows yet')).toBeInTheDocument()
  })
  it('renders windows with decisions, unknown cells and source labels', async () => {
    page(handler([w('2026-11-29T10:00:00Z'), w('2026-11-29T10:05:00Z', { sufficient: false, count_total: 12, decision: 'unknown', unknown: true, reason: 'insufficient_samples', source: 'synthetic' }), w('2026-11-29T10:10:00Z', { payment_failure_rate: 2.4, p95_latency_ms: 620, decision: 'block' })]))
    const table = await screen.findByRole('table')
    expect(within(table).getByText('Block')).toBeInTheDocument()
    expect(within(table).getByText('Unknown')).toBeInTheDocument()
    expect(within(table).getAllByText('unknown').length).toBeGreaterThan(0)
    expect(within(table).getByText('synthetic')).toBeInTheDocument()
    expect(within(table).getByText('2.40%')).toBeInTheDocument()
    expect(await screen.findByTestId('health')).toHaveTextContent('critical')
  })
  it('offers the synthetic generator only in a local environment', async () => {
    page(handler([w('2026-11-29T10:00:00Z')], 'local'))
    expect(await screen.findByRole('button', { name: 'Send regression window' })).toBeInTheDocument()
  })
  it('hides the synthetic generator in a deployed environment', async () => {
    page(handler([w('2026-11-29T10:00:00Z')], 'deployed'))
    await screen.findByRole('table')
    expect(screen.queryByRole('button', { name: /Send .* window/ })).not.toBeInTheDocument()
  })
})
