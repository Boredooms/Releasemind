import { describe, expect, it, vi, beforeEach } from 'vitest'
import { renderHook, waitFor } from '@testing-library/react'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import type { ReactNode } from 'react'
import { ApiContext, createApiClient } from '@/lib/api'
import { useDashboard, useMe, useReleases } from '@/lib/queries'
import { useUi } from '@/stores/ui'

// Test-only transport: records every request the app tries to make.
function harness(me: unknown) {
  const calls: string[] = []
  const fetchImpl = vi.fn(async (url: string) => {
    const path = url.replace(/^https?:\/\/[^/]+\/api\/v1/, '')
    calls.push(path)
    const body = path === '/me' ? me : path === '/dashboard' ? { counts: {} } : { items: [] }
    return new Response(JSON.stringify(body), { status: 200 })
  }) as unknown as typeof fetch
  const client = createApiClient(async () => 'tok', () => useUi.getState().activeOrgId, fetchImpl)
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  const wrapper = ({ children }: { children: ReactNode }) => (
    <QueryClientProvider client={qc}>
      <ApiContext.Provider value={client}>{children}</ApiContext.Provider>
    </QueryClientProvider>
  )
  return { calls, wrapper }
}

const ORG = { id: 'org-1', name: 'PayFlow', slug: 'payflow', role: 'owner', permissions: [] }
const user = { id: 'u1', email: 't@x.test', name: null }

describe('organisation guard', () => {
  beforeEach(() => useUi.setState({ activeOrgId: null }))

  it('fires no org-scoped request for a signed-in user with no organisation', async () => {
    const { calls, wrapper } = harness({ user, organizations: [], active_organization_id: null })
    const { result } = renderHook(() => ({ me: useMe(), dash: useDashboard(), rel: useReleases() }), { wrapper })
    await waitFor(() => expect(result.current.me.isSuccess).toBe(true))
    await new Promise((r) => setTimeout(r, 50))
    expect(calls).toEqual(['/me'])
  })

  it('does not trust a stale persisted organisation the user does not belong to', async () => {
    useUi.setState({ activeOrgId: 'someone-elses-org' })
    const { calls, wrapper } = harness({ user, organizations: [ORG], active_organization_id: 'org-1' })
    const { result } = renderHook(() => ({ me: useMe(), rel: useReleases() }), { wrapper })
    await waitFor(() => expect(result.current.me.isSuccess).toBe(true))
    await new Promise((r) => setTimeout(r, 50))
    expect(calls).toEqual(['/me'])
  })

  it('starts the org-scoped calls once an organisation exists and is active', async () => {
    const { calls, wrapper } = harness({ user, organizations: [ORG], active_organization_id: 'org-1' })
    useUi.setState({ activeOrgId: 'org-1' })
    const { result } = renderHook(() => ({ me: useMe(), dash: useDashboard(), rel: useReleases() }), { wrapper })
    await waitFor(() => expect(result.current.dash.isSuccess && result.current.rel.isSuccess).toBe(true))
    expect(calls.sort()).toEqual(['/dashboard', '/me', '/releases'])
  })
})
