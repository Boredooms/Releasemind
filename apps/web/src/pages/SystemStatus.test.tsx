import { describe, expect, it } from 'vitest'
import { render, screen } from '@testing-library/react'
import { outboxState, StatusTable } from '@/pages/SystemStatus'
import { firstBlock, keyMoments } from '@/pages/Autopsy'
import type { SystemStatus } from '@/lib/telemetry'

const base: SystemStatus = { status: 'ok', database: 'ok', redis: 'ok', outbox: { pending: 0, oldest_pending_seconds: null, dead_letters: 0 }, ai: 'configured', environment: 'local', checked_at: '2026-11-29T10:00:00Z' }

describe('system status', () => {
  it('outbox lag beyond 120 s or any dead letter is degraded; no stats is unknown', () => {
    expect(outboxState(base.outbox)).toBe('ok')
    expect(outboxState({ pending: 3, oldest_pending_seconds: 120, dead_letters: 0 })).toBe('ok')
    expect(outboxState({ pending: 3, oldest_pending_seconds: 121, dead_letters: 0 })).toBe('degraded')
    expect(outboxState({ pending: 0, oldest_pending_seconds: null, dead_letters: 1 })).toBe('degraded')
    expect(outboxState(null)).toBe('unknown')
  })
  it('renders each dependency with its real state', () => {
    render(<StatusTable s={{ ...base, redis: 'unreachable', ai: 'not_configured' }} />)
    expect(screen.getByTestId('state-redis')).toHaveTextContent('unreachable')
    expect(screen.getByTestId('state-ai')).toHaveTextContent('not configured')
    expect(screen.getByText(/NVIDIA_API_KEY is not set/)).toBeInTheDocument()
  })
})

describe('autopsy helpers', () => {
  const w = (start: string, decision: 'pass' | 'block' | 'unknown' | null) => ({ window_start: start, decision }) as never
  it('finds the first blocking window and ignores unknown', () => {
    expect(firstBlock([w('2026-11-29T10:10:00Z', 'block'), w('2026-11-29T10:00:00Z', 'unknown'), w('2026-11-29T10:05:00Z', 'pass')])).toMatchObject({ window_start: '2026-11-29T10:10:00Z' })
    expect(firstBlock([w('2026-11-29T10:00:00Z', 'unknown')])).toBeUndefined()
  })
  it('keeps only the key moments of the timeline', () => {
    const e = (action: string) => ({ id: action, occurred_at: '', actor_type: 'system', actor_label: null, action, before: null, after: null })
    expect(keyMoments([e('release.started'), e('apikey.created'), e('flagsmith.state.verified'), e('release.rolled_back')]).map((x) => x.action)).toEqual(['release.started', 'flagsmith.state.verified', 'release.rolled_back'])
  })
})