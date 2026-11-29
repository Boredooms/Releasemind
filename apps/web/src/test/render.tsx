import { render } from '@testing-library/react'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { MemoryRouter } from 'react-router-dom'
import type { ReactElement } from 'react'
import { ApiContext, createApiClient } from '@/lib/api'
import { useUi } from '@/stores/ui'

export interface Call { method: string; path: string; body?: unknown }
type Handler = (call: Call) => { status?: number; body: unknown } | undefined

/**
 * Test-only transport. It stands in for the network so component logic can be exercised
 * without a server; nothing here is reachable from production code.
 */
export function renderWithApp(ui: ReactElement, opts: { org?: string | null; handler: Handler; route?: string }) {
  const calls: Call[] = []
  useUi.setState({ activeOrgId: opts.org === undefined ? 'org-1' : opts.org })
  const fetchImpl = (async (url: string, init?: RequestInit) => {
    const call: Call = { method: init?.method ?? 'GET', path: url.replace(/^https?:\/\/[^/]+\/api\/v1/, ''), body: init?.body ? JSON.parse(String(init.body)) : undefined }
    calls.push(call)
    const r = opts.handler(call) ?? { status: 404, body: { error: { code: 'resource.not_found', message: 'not found' } } }
    return new Response(JSON.stringify(r.body), { status: r.status ?? 200 })
  }) as unknown as typeof fetch
  const client = createApiClient(async () => 'tok', () => useUi.getState().activeOrgId, fetchImpl)
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false, refetchInterval: false }, mutations: { retry: false } } })
  const view = render(
    <QueryClientProvider client={qc}>
      <ApiContext.Provider value={client}>
        <MemoryRouter initialEntries={[opts.route ?? '/']}>{ui}</MemoryRouter>
      </ApiContext.Provider>
    </QueryClientProvider>,
  )
  return { ...view, calls }
}

export const ME = {
  user: { id: 'u1', email: 'testuser1@example.test', name: 'Test User' },
  organizations: [{ id: 'org-1', name: 'PayFlow', slug: 'payflow', role: 'owner', permissions: ['apikey:manage', 'project:create', 'integration:manage', 'approval:decide', 'release:create', 'project:update'] }],
  active_organization_id: 'org-1',
}
export const PROJECT = { id: 'p1', name: 'proj_payflow', slug: 'proj-payflow', description: null, repository_full_name: 'Boredooms/test-demo', default_environment: 'production', created_at: '2026-11-29T10:00:00Z' }
