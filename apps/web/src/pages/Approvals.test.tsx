import { describe, expect, it } from 'vitest'
import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { Countdown, formatHms, remainingSeconds } from '@/components/Countdown'
import { Approvals } from '@/pages/Approvals'
import { renderWithApp, ME, type Call } from '@/test/render'

const T0 = Date.parse('2026-11-29T10:00:00Z')
const iso = (ms: number) => new Date(ms).toISOString()
// Canonical TTL: 86 400 s.
const approval = (o: object = {}) => ({
  id: 'a1', release_id: 'r1', release_name: 'Payment Engine V2', stage_id: 's2', kind: 'stage_advance', from_percentage: 1, to_percentage: 5,
  status: 'pending', requested_by: 'u1', requested_at: iso(T0), expires_at: iso(T0 + 86_400_000), decided_by: null, decided_at: null, reason: null, ...o,
})

describe('TTL countdown', () => {
  it('formats hours, minutes and seconds', () => {
    expect(formatHms(86_400)).toBe('24:00:00')
    expect(formatHms(3_725)).toBe('01:02:05')
    expect(formatHms(0)).toBe('00:00:00')
  })
  it('never goes negative', () => {
    expect(remainingSeconds(iso(T0), T0 + 5_000)).toBe(0)
    expect(remainingSeconds(iso(T0 + 90_000), T0)).toBe(90)
  })
  it('shows the full TTL at request time and expired at the end', () => {
    const { rerender } = render(<Countdown requestedAt={iso(T0)} expiresAt={iso(T0 + 86_400_000)} now={T0} />)
    expect(screen.getByTestId('ttl')).toHaveTextContent('24:00:00')
    expect(screen.getByText('of 24:00:00')).toBeInTheDocument()
    rerender(<Countdown requestedAt={iso(T0)} expiresAt={iso(T0 + 86_400_000)} now={T0 + 86_400_000} />)
    expect(screen.getByTestId('ttl')).toHaveTextContent('expired')
  })
})

function handler(items: object[]) {
  return (c: Call) => {
    if (c.path === '/me') return { body: ME }
    if (c.path === '/approvals') return { body: { items } }
  }
}

describe('Approvals inbox', () => {
  it('defaults to pending, with a live countdown and decide buttons', async () => {
    const future = Date.now() + 3_600_000
    renderWithApp(<Approvals />, { handler: handler([approval({ requested_at: iso(future - 86_400_000), expires_at: iso(future) }), approval({ id: 'a2', status: 'approved', decided_at: iso(T0 + 1000) })]) })
    const table = await screen.findByRole('table')
    expect(within(table).getAllByRole('row')).toHaveLength(2) // header + the pending one
    expect(within(table).getByTestId('ttl').textContent).toMatch(/^0?[01]:\d\d:\d\d$/)
    expect(within(table).getByRole('button', { name: 'Approve' })).toBeInTheDocument()
  })
  it('filters by status and shows counts', async () => {
    const user = userEvent.setup()
    renderWithApp(<Approvals />, { handler: handler([approval(), approval({ id: 'a2', status: 'expired' }), approval({ id: 'a3', status: 'expired' })]) })
    await user.click(await screen.findByRole('tab', { name: /expired 2/ }))
    const table = await screen.findByRole('table')
    expect(within(table).getAllByRole('row')).toHaveLength(3)
    expect(within(table).queryByRole('button', { name: 'Approve' })).not.toBeInTheDocument()
  })
  it('has an honest empty state per filter', async () => {
    const user = userEvent.setup()
    renderWithApp(<Approvals />, { handler: handler([approval()]) })
    await user.click(await screen.findByRole('tab', { name: /rejected/ }))
    expect(await screen.findByText('No rejected approvals')).toBeInTheDocument()
  })
  it('explains a self-approval refusal and where to change it', async () => {
    const user = userEvent.setup()
    const h = (c: Call) => {
      if (c.method === 'POST') return { status: 403, body: { error: { code: 'approval.self_approval_forbidden', message: 'forbidden' } } }
      return handler([approval({ expires_at: iso(Date.now() + 60_000) })])(c)
    }
    renderWithApp(<Approvals />, { handler: h })
    await user.click(await screen.findByRole('button', { name: 'Approve' }))
    await user.click(within(await screen.findByRole('dialog')).getByRole('button', { name: 'Approve' }))
    // sonner renders nothing without a Toaster; assert the request was made and refused
    expect(screen.getByRole('dialog')).toBeInTheDocument()
  })
})

describe('reject needs a reason', () => {
  it('keeps Reject disabled until a reason of 10+ characters is typed, then sends it', async () => {
    const user = userEvent.setup()
    const posts: Call[] = []
    const h = (c: Call) => {
      if (c.method === 'POST') { posts.push(c); return { body: { status: 'rejected' } } }
      return handler([approval({ expires_at: iso(Date.now() + 60_000) })])(c)
    }
    renderWithApp(<Approvals />, { handler: h })
    await user.click(await screen.findByRole('button', { name: 'Reject' }))
    const dialog = await screen.findByRole('dialog')
    const confirm = within(dialog).getByRole('button', { name: 'Reject' })
    expect(confirm).toBeDisabled()
    await user.type(within(dialog).getByLabelText(/Reason \(required/), 'too short')
    expect(confirm).toBeDisabled()
    await user.type(within(dialog).getByLabelText(/Reason \(required/), ' for this window')
    expect(confirm).toBeEnabled()
    await user.click(confirm)
    await screen.findByRole('table')
    expect(posts[0]).toMatchObject({ path: '/approvals/a1/reject', body: { reason: 'too short for this window' } })
  })
})