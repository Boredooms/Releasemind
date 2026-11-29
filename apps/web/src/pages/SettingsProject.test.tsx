import { describe, expect, it } from 'vitest'
import { screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { ProjectSettings } from '@/pages/Settings'
import { AiSummary } from '@/components/AiSummary'
import { renderWithApp, ME, PROJECT, type Call } from '@/test/render'

const FS = { connected: true, integration: { id: 'i1', provider: 'flagsmith', project_id: 'p1', status: 'connected', external_project_id: '57058', external_environment: 'Development', credential_prefix: 'gbGY', last_checked_at: null, last_error_class: null, metadata: {} } }
const GH = {
  configured: true, app: { slug: 'releasemind-application', name: 'ReleaseMind Application', id: 5976485 }, repository: 'Boredooms/test-demo', installed: true,
  installation: { id: 187103118, account: 'Boredooms', repository_selection: 'selected', events: ['pull_request', 'check_run'], permissions: {} },
}
const REPOS = { app: { slug: 'releasemind-application', name: 'ReleaseMind Application', html_url: '' }, items: [{ full_name: 'Boredooms/test-demo', private: false, default_branch: 'main', html_url: '', pushed_at: null, installation_id: 187103118, account: 'Boredooms' }] }

function handler(over: Partial<Record<string, { status?: number; body: unknown }>> = {}) {
  return (c: Call) => {
    const key = c.path.split('?')[0]
    if (over[key]) return over[key]
    if (key === '/me') return { body: ME }
    if (key === '/projects') return { body: { items: [PROJECT] } }
    if (key === '/integrations/flagsmith') return { body: FS }
    if (key === '/integrations/github/status') return { body: GH }
    if (key === '/integrations/github/repositories') return { body: REPOS }
  }
}

describe('Settings → project card', () => {
  it('shows project identity, the Flagsmith mapping defaulting to payment.failed, and the GitHub connection', async () => {
    renderWithApp(<ProjectSettings />, { handler: handler() })
    expect(await screen.findByText('proj-payflow')).toBeInTheDocument()
    expect(await screen.findByLabelText('Business failure event')).toHaveValue('payment.failed')
    expect(await screen.findByTestId('gh-installed')).toHaveTextContent('installed')
    // The repository comes from the app's own list, not a free-text guess.
    const picker = await screen.findByRole('combobox', { name: 'Repository' })
    expect(within(picker).getByRole('option', { name: 'Boredooms/test-demo' })).toBeInTheDocument()
  })
  it('says Flagsmith is not connected instead of showing a mapping form', async () => {
    renderWithApp(<ProjectSettings />, { handler: handler({ '/integrations/flagsmith': { body: { connected: false, integration: null } } }) })
    expect(await screen.findByText(/Flagsmith isn’t connected for this project/)).toBeInTheDocument()
    expect(screen.queryByLabelText('Business failure event')).not.toBeInTheDocument()
  })
  it('names the missing server variables when the GitHub App is not configured', async () => {
    renderWithApp(<ProjectSettings />, { handler: handler({ '/integrations/github/status': { body: { configured: false, missing: ['GITHUB_APP_ID', 'GITHUB_PRIVATE_KEY'], repository: null, installed: false } } }) })
    expect(await screen.findByText(/GITHUB_APP_ID, GITHUB_PRIVATE_KEY/)).toBeInTheDocument()
  })
})

describe('AI summary', () => {
  it('labels generated text as advisory and shows model and cost', async () => {
    const user = userEvent.setup()
    renderWithApp(<AiSummary releaseId="r1" />, {
      handler: (c) => c.path === '/releases/r1/insights' ? { body: { insight: 'Stage 5 blocked on payment failure 2.4 %.', ai_generated: true, advisory_only: true, model: 'nvidia/nemotron', generated_at: new Date().toISOString(), based_on_decisions: 2, usage: { prompt_tokens: 10, completion_tokens: 20, total_tokens: 30, latency_ms: 900 } } } : { body: ME },
    })
    await user.click(screen.getByRole('button', { name: 'Summarise this release' }))
    expect(await screen.findByText('AI-generated · advisory only')).toBeInTheDocument()
    expect(screen.getByText('nvidia/nemotron')).toBeInTheDocument()
    expect(screen.getByText(/30 tokens/)).toBeInTheDocument()
  })
  it('reports a missing key rather than inventing a summary', async () => {
    const user = userEvent.setup()
    renderWithApp(<AiSummary releaseId="r1" />, { handler: () => ({ status: 503, body: { error: { code: 'ai.not_configured', message: 'AI insights need NVIDIA_API_KEY to be set.' } } }) })
    await user.click(screen.getByRole('button', { name: 'Summarise this release' }))
    expect(await screen.findByText(/NVIDIA_API_KEY/)).toBeInTheDocument()
    expect(screen.queryByText('AI-generated · advisory only')).not.toBeInTheDocument()
  })
})
