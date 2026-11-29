import { render, screen } from '@testing-library/react'
import { describe, expect, it, vi } from 'vitest'
import { MemoryRouter } from 'react-router-dom'
import { ApiError } from '@/lib/api'
import { DecisionBadge, StatusBadge } from '@/components/status'
import { EmptyState, ErrorState, ForbiddenState, LoadingState, NotConnected, UnknownState } from '@/components/states'
import { StageRail } from '@/components/StageRail'
import { Breadcrumbs } from '@/components/shell/Breadcrumbs'
import type { Stage } from '@/lib/types'

describe('status badges', () => {
  it('renders unknown distinctly from pass and block, with text not only colour', () => {
    const { container } = render(
      <>
        <DecisionBadge result="pass" />
        <DecisionBadge result="block" />
        <DecisionBadge result="unknown" />
      </>,
    )
    expect(screen.getByText('Pass')).toBeInTheDocument()
    expect(screen.getByText('Block')).toBeInTheDocument()
    const unknown = screen.getByText('Unknown').closest('span')!
    expect(unknown.className).toContain('border-dashed')
    expect(container.querySelectorAll('svg').length).toBe(3)
  })

  it('shows an unrecognised release status as unknown rather than healthy', () => {
    render(<StatusBadge status="mystery" />)
    expect(screen.getByText('Mystery').closest('span')!.className).toContain('border-dashed')
  })
})

describe('state views', () => {
  it('loading exposes an accessible status', () => {
    render(<LoadingState label="Loading releases" />)
    expect(screen.getByRole('status', { name: 'Loading releases' })).toBeInTheDocument()
  })
  it('empty, unknown and not-connected explain themselves', () => {
    render(<><EmptyState title="No releases yet">Create one.</EmptyState><UnknownState /><NotConnected capability="Segments" milestone="M3" endpoint="GET /x" /></>)
    expect(screen.getByText('No releases yet')).toBeInTheDocument()
    expect(screen.getByText(/never counts as healthy/)).toBeInTheDocument()
    expect(screen.getByText('Segments isn’t connected yet')).toBeInTheDocument()
  })
  it('error shows code and request id and offers retry', async () => {
    const retry = vi.fn()
    render(<ErrorState error={new ApiError(500, 'internal.error', 'Internal error.', [], 'req-9')} onRetry={retry} />)
    expect(screen.getByText(/internal.error · req-9/)).toBeInTheDocument()
    screen.getByRole('button', { name: /retry/i }).click()
    expect(retry).toHaveBeenCalledOnce()
  })
  it('a 403 becomes a permission state, not a generic error', () => {
    render(<ErrorState error={new ApiError(403, 'authz.forbidden', 'x', [{ field: 'permission', issue: 'release:start' }])} />)
    expect(screen.getByText('release:start')).toBeInTheDocument()
    render(<ForbiddenState />)
  })
  it('network failure is labelled as unreachable', () => {
    render(<ErrorState error={new ApiError(0, 'network.unreachable', 'The control plane is unreachable.')} />)
    expect(screen.getByText('Control plane unreachable')).toBeInTheDocument()
  })
})

describe('StageRail', () => {
  const stages: Stage[] = [1, 5, 10].map((p, i) => ({
    id: `s${p}`, position: i + 1, percentage: p, requires_approval: true, window_closes_at: null,
    status: i === 0 ? 'active' : 'pending',
  }))
  it('marks only verified-active stages as reached and flags the current step', () => {
    render(<StageRail stages={stages} currentStageId="s1" />)
    expect(screen.getAllByLabelText('verified')).toHaveLength(1)
    expect(screen.getAllByRole('listitem')[0]).toHaveAttribute('aria-current', 'step')
  })
})

describe('Breadcrumbs', () => {
  it('shortens ids and labels segments', () => {
    render(<MemoryRouter><Breadcrumbs path="/app/releases/0193a9c2-1111-7000-8000-000000000000" /></MemoryRouter>)
    expect(screen.getByText('Releases')).toBeInTheDocument()
    expect(screen.getByText('0193a9c2')).toHaveAttribute('aria-current', 'page')
  })
})
