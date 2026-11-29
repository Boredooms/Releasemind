import { describe, expect, it, vi } from 'vitest'
import { ApiError, createApiClient } from '@/lib/api'
import { absoluteTime, humanize, maskTail, ms, pct, relativeTime } from '@/lib/format'
import { slugify } from '@/lib/slug'
import { MATRIX, ROLES } from '@/lib/roles'
import { seriesFromDecisions } from '@/pages/Observatory'
import type { Decision } from '@/lib/types'

function jsonResponse(status: number, body: unknown): Response {
  return new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } })
}

describe('api client', () => {
  it('sends bearer token and organisation header, never in the URL', async () => {
    const fetchMock = vi.fn().mockResolvedValue(jsonResponse(200, { ok: true }))
    const api = createApiClient(async () => 'tok_123', () => 'org-1', fetchMock as unknown as typeof fetch)
    await api.get('/me')
    const [url, init] = fetchMock.mock.calls[0] as [string, RequestInit]
    expect(url).toContain('/api/v1/me')
    expect(url).not.toContain('tok_123')
    expect((init.headers as Record<string, string>).Authorization).toBe('Bearer tok_123')
    expect((init.headers as Record<string, string>)['X-Organization-Id']).toBe('org-1')
  })

  it('maps the error envelope to ApiError with code and request id', async () => {
    const env = { error: { code: 'release.invalid_transition', message: 'nope', details: [], request_id: 'r1', retryable: false } }
    const api = createApiClient(async () => 't', () => null, vi.fn().mockResolvedValue(jsonResponse(409, env)) as unknown as typeof fetch)
    await expect(api.post('/releases/x/start')).rejects.toMatchObject({ status: 409, code: 'release.invalid_transition', requestId: 'r1' })
  })

  it('reports an unreachable control plane as retryable status 0', async () => {
    const api = createApiClient(async () => 't', () => null, vi.fn().mockRejectedValue(new TypeError('fetch failed')) as unknown as typeof fetch)
    const err = await api.get('/me').catch((e) => e)
    expect(err).toBeInstanceOf(ApiError)
    expect(err).toMatchObject({ status: 0, code: 'network.unreachable', retryable: true })
  })
})

describe('format', () => {
  it('never renders a missing number as zero', () => {
    expect(pct(null)).toBe('—')
    expect(pct(undefined)).toBe('—')
    expect(ms(null)).toBe('—')
    expect(pct(0.8)).toBe('0.8%')
    expect(ms(280)).toBe('280 ms')
  })
  it('formats relative and absolute time', () => {
    const now = Date.parse('2026-11-29T10:00:00Z')
    expect(relativeTime('2026-11-29T09:55:00Z', now)).toMatch(/5 minutes ago/)
    expect(relativeTime(null)).toBe('—')
    expect(absoluteTime(null)).toBe('—')
  })
  it('humanizes and masks', () => {
    expect(humanize('awaiting_approval')).toBe('Awaiting Approval')
    expect(maskTail('abcd')).toBe('••••abcd')
    expect(maskTail(null)).toBe('—')
  })
})

describe('slugify', () => {
  it('produces schema-valid slugs', () => {
    const re = /^[a-z0-9][a-z0-9-]{1,38}[a-z0-9]$/
    for (const s of ['PayFlow', 'Payment Engine V2', '  Hello,   World!! ', 'proj_payflow']) expect(slugify(s)).toMatch(re)
    expect(slugify('A'.repeat(80)).length).toBeLessThanOrEqual(40)
  })
})

describe('roles reference matrix', () => {
  it('matches the authoritative sample rows', () => {
    const row = (p: string) => MATRIX.find(([k]) => k === p)![1]
    expect(row('org:delete')).toEqual(['owner'])
    expect(row('approval:decide')).toEqual(['owner', 'admin', 'approver'])
    expect(row('release:kill')).not.toContain('release_manager')
    expect(ROLES).toHaveLength(6)
  })
})

describe('seriesFromDecisions', () => {
  const base = { release_id: 'r', release_name: 'n', stage_id: 's', window_start: '', sample_count: 1000, sufficient: true, telemetry_source: 'application', evaluator_version: 'v1', evaluated_at: '' }
  const d = (end: string, result: Decision['result'], observed: number | null): Decision => ({
    ...base, id: end, window_end: end, result,
    checks: [{ name: 'payment_failure_rate', observed, threshold: 1.5, comparator: '<=', passed: observed == null ? null : observed <= 1.5 }],
  })
  it('keeps unknown windows as null, never zero', () => {
    const s = seriesFromDecisions([d('2026-11-29T10:10:00Z', 'unknown', null), d('2026-11-29T10:00:00Z', 'pass', 0.8), d('2026-11-29T10:05:00Z', 'block', 2.4)], 'payment_failure_rate')
    expect(s.map((p) => p.value)).toEqual([0.8, 2.4, null])
  })
  it('treats an unknown decision as unknown even if a stale observed value exists', () => {
    const s = seriesFromDecisions([d('2026-11-29T10:00:00Z', 'unknown', 0.8)], 'payment_failure_rate')
    expect(s[0].value).toBeNull()
  })
})
