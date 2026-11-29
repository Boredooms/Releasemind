import { createContext, useContext, useMemo, type ReactNode } from 'react'
import { useAuth } from '@clerk/react'
import { useUi } from '@/stores/ui'

// The localhost default applies to `vite dev` only; a production build without VITE_API_BASE_URL
// calls its own origin, so a missing variable shows up as failing requests, not a hidden localhost call.
const BASE = (import.meta.env.VITE_API_BASE_URL ?? (import.meta.env.DEV ? 'http://localhost:8080' : '')).replace(/\/$/, '')

export class ApiError extends Error {
  constructor(
    public status: number,
    public code: string,
    message: string,
    public details: { field?: string; issue?: string }[] = [],
    public requestId?: string,
    public retryable = false,
  ) {
    super(message)
  }
}

export interface ApiClient {
  get<T>(path: string): Promise<T>
  post<T>(path: string, body?: unknown): Promise<T>
  put<T>(path: string, body?: unknown): Promise<T>
  patch<T>(path: string, body?: unknown): Promise<T>
  del<T>(path: string): Promise<T>
}

export type TokenSource = () => Promise<string | null>

export function createApiClient(getToken: TokenSource, getOrg: () => string | null, fetchImpl: typeof fetch = fetch): ApiClient {
  async function request<T>(method: string, path: string, body?: unknown): Promise<T> {
    const token = await getToken()
    const org = getOrg()
    const headers: Record<string, string> = { Accept: 'application/json' }
    if (token) headers.Authorization = `Bearer ${token}`
    if (org) headers['X-Organization-Id'] = org
    if (body !== undefined) headers['Content-Type'] = 'application/json'
    let res: Response
    try {
      res = await fetchImpl(`${BASE}/api/v1${path}`, { method, headers, body: body === undefined ? undefined : JSON.stringify(body) })
    } catch {
      throw new ApiError(0, 'network.unreachable', 'The control plane is unreachable.', [], undefined, true)
    }
    const text = await res.text()
    const json = text ? safeParse(text) : null
    if (!res.ok) {
      const e = (json as { error?: { code?: string; message?: string; details?: never[]; request_id?: string; retryable?: boolean } } | null)?.error
      throw new ApiError(res.status, e?.code ?? 'internal.error', e?.message ?? `Request failed (${res.status})`, e?.details ?? [], e?.request_id, e?.retryable ?? res.status >= 500)
    }
    return json as T
  }
  return { get: (p) => request('GET', p), post: (p, b) => request('POST', p, b ?? {}), put: (p, b) => request('PUT', p, b ?? {}), patch: (p, b) => request('PATCH', p, b ?? {}), del: (p) => request('DELETE', p) }
}

function safeParse(t: string): unknown {
  try {
    return JSON.parse(t)
  } catch {
    return null
  }
}

const Ctx = createContext<ApiClient | null>(null)

export function ApiProvider({ children }: { children: ReactNode }) {
  const { getToken } = useAuth()
  const client = useMemo(() => createApiClient(() => getToken(), () => useUi.getState().activeOrgId), [getToken])
  return <Ctx.Provider value={client}>{children}</Ctx.Provider>
}

export function useApi(): ApiClient {
  const c = useContext(Ctx)
  if (!c) throw new Error('ApiProvider missing')
  return c
}

export { Ctx as ApiContext }