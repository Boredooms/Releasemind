import { describe, expect, it } from 'vitest'
import { screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { ApiKeys, auditFor, keyState, SecretOnce } from '@/pages/ApiKeys'
import { renderWithApp, ME, PROJECT, type Call } from '@/test/render'

const SECRET = 'rm_live_ABCDEF0123456789secretsecretsecret'
const key = (o: object = {}) => ({ id: 'k1', project_id: 'p1', name: 'payments-api', prefix: 'rm_live_ABCD', scopes: ['telemetry:write'], created_at: '2026-11-29T10:00:00Z', last_used_at: null, revoked_at: null, ...o })

function handler(state: { keys: object[]; audit: object[] }) {
  return (c: Call) => {
    if (c.path === '/me') return { body: ME }
    if (c.path === '/projects') return { body: { items: [PROJECT] } }
    if (c.path === '/audit-logs') return { body: { items: state.audit } }
    if (c.path === '/projects/p1/api-keys' && c.method === 'GET') return { body: { items: state.keys } }
    if (c.path === '/projects/p1/api-keys' && c.method === 'POST') {
      state.keys = [key({ name: (c.body as { name: string }).name }), ...state.keys]
      return { status: 201, body: { key: key({ name: (c.body as { name: string }).name }), secret: SECRET, shown_once: true } }
    }
    if (c.path === '/projects/p1/api-keys/k1' && c.method === 'DELETE') {
      state.keys = [key({ revoked_at: '2026-11-29T11:00:00Z' })]
      state.audit = [{ id: 'a2', occurred_at: '2026-11-29T11:00:00Z', actor_type: 'user', actor_id: 'u1', actor_label: null, action: 'apikey.revoked', subject_type: 'apikey', subject_id: 'k1', release_id: null, result: 'success' }]
      return { body: { revoked: true, changed: true } }
    }
  }
}

describe('API keys', () => {
  it('lists the prefix only and says "never" for an unused key', async () => {
    renderWithApp(<ApiKeys />, { handler: handler({ keys: [key()], audit: [] }) })
    expect(await screen.findByText('payments-api')).toBeInTheDocument()
    expect(screen.getByText('rm_live_ABCD…')).toBeInTheDocument()
    expect(screen.getByText('never')).toBeInTheDocument()
    expect(screen.queryByText(SECRET)).not.toBeInTheDocument()
  })

  it('shows the full secret once after creation, then drops it', async () => {
    const user = userEvent.setup()
    renderWithApp(<ApiKeys />, { handler: handler({ keys: [], audit: [] }) })
    await user.click(await screen.findByRole('button', { name: /new key/i }))
    await user.type(await screen.findByLabelText('Name'), 'ci-pipeline')
    await user.click(screen.getByRole('button', { name: 'Create key' }))
    expect(await screen.findByTestId('secret')).toHaveTextContent(SECRET)
    // The list that follows holds the prefix only.
    expect(await screen.findAllByText('rm_live_ABCD…')).not.toHaveLength(0)
    await user.click(screen.getByRole('button', { name: /i have stored it/i }))
    await waitFor(() => expect(screen.queryByText(SECRET)).not.toBeInTheDocument())
  })

  it('revokes a key, then shows who revoked it and when from the audit log', async () => {
    const user = userEvent.setup()
    const { calls } = renderWithApp(<ApiKeys />, { handler: handler({ keys: [key()], audit: [] }) })
    await user.click(await screen.findByRole('button', { name: 'Revoke' }))
    const dialog = await screen.findByRole('dialog')
    await user.click(within(dialog).getByRole('button', { name: 'Revoke key' }))
    await waitFor(() => expect(calls.some((c) => c.method === 'DELETE' && c.path === '/projects/p1/api-keys/k1')).toBe(true))
    expect(await screen.findByText('revoked')).toBeInTheDocument()
    expect(await screen.findByText('You (Test User)')).toBeInTheDocument()
    expect(screen.queryByRole('button', { name: 'Revoke' })).not.toBeInTheDocument()
  })

  it('refuses the screen without apikey:manage', async () => {
    const me = { ...ME, organizations: [{ ...ME.organizations[0], permissions: [] }] }
    renderWithApp(<ApiKeys />, { handler: (c) => (c.path === '/me' ? { body: me } : c.path === '/projects' ? { body: { items: [PROJECT] } } : { body: { items: [] } }) })
    expect(await screen.findByText(/apikey:manage/)).toBeInTheDocument()
  })

  it('has pure helpers for state and audit lookup', () => {
    expect(keyState(key() as never)).toBe('active')
    expect(keyState(key({ revoked_at: 'x' }) as never)).toBe('revoked')
    expect(auditFor('k1', [{ subject_id: 'k2', action: 'apikey.revoked' } as never], 'apikey.revoked')).toBeUndefined()
  })

  it('SecretOnce renders only what it is given', () => {
    renderWithApp(<SecretOnce created={{ key: key() as never, secret: SECRET, shown_once: true }} onClose={() => {}} />, { handler: () => undefined })
    expect(screen.getByTestId('secret')).toHaveTextContent(SECRET)
  })
})
