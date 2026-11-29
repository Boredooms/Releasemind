import { describe, expect, it } from 'vitest'
import { screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { AiChange } from '@/components/AiChange'
import { diffLines, diffStats, hunks } from '@/lib/diff'
import { renderWithApp, ME, type Call } from '@/test/render'

describe('diffLines', () => {
  it('marks added and removed lines and keeps the rest', () => {
    const d = diffLines('a\nb\nc\n', 'a\nB\nc\nd\n')
    expect(diffStats(d)).toEqual({ added: 2, removed: 1 })
    expect(d.filter((l) => l.kind === 'same').map((l) => l.text)).toEqual(['a', 'c', ''])
  })
  it('collapses long unchanged runs', () => {
    const before = Array.from({ length: 30 }, (_, i) => `line ${i}`).join('\n')
    const after = before.replace('line 15', 'line fifteen')
    const h = hunks(diffLines(before, after), 2)
    expect(h.filter((x) => x.kind === 'skip').length).toBe(2)
  })
})

const ORIGINAL = '# test-demo\n'
const PROPOSED = '# test-demo\n\nRolled out with ReleaseMind.\n'

function handler(calls: Call[], openStatus = 201) {
  return (c: Call) => {
    calls.push(c)
    if (c.path === '/me') return { body: ME }
    if (c.path.startsWith('/integrations/github/files')) return { body: { repository: 'Boredooms/test-demo', branch: 'main', items: [{ path: 'README.md', size: 13 }] } }
    if (c.path === '/integrations/github/ai-edit') return { body: { repository: 'Boredooms/test-demo', branch: 'main', path: 'README.md', base_sha: 'abc', original: ORIGINAL, proposed: PROPOSED, changed: true, ai_generated: true, model: 'nvidia/nemotron', usage: { total_tokens: 812, latency_ms: 4200 } } }
    if (c.path === '/integrations/github/pull-requests') {
      return openStatus === 201
        ? { status: 201, body: { number: 7, url: 'https://github.com/Boredooms/test-demo/pull/7', branch: 'releasemind/change-x', path: 'README.md' } }
        : { status: 409, body: { error: { code: 'github.file_changed', message: 'The file changed on the default branch after the proposal. Propose the change again.' } } }
    }
  }
}

describe('Change with AI', () => {
  it('proposes, shows the diff, and opens the pull request only on request with the reviewed content', async () => {
    const user = userEvent.setup()
    const calls: Call[] = []
    renderWithApp(<AiChange projectId="p1" />, { handler: handler(calls) })
    await screen.findByRole('option', { name: 'README.md' })
    await user.selectOptions(screen.getByLabelText('File'), 'README.md')
    await user.type(screen.getByLabelText('What should change'), 'Mention the rollout')
    await user.click(screen.getByRole('button', { name: /Propose change/ }))
    expect(await screen.findByTestId('diff')).toHaveTextContent('+ Rolled out with ReleaseMind.')
    expect(screen.getByText('AI-proposed · review before opening')).toBeInTheDocument()
    // Nothing was written yet.
    expect(calls.some((c) => c.path === '/integrations/github/pull-requests')).toBe(false)
    await user.click(screen.getByRole('button', { name: /Open pull request/ }))
    expect(await screen.findByRole('link', { name: /Open on GitHub/ })).toHaveAttribute('href', 'https://github.com/Boredooms/test-demo/pull/7')
    const pr = calls.find((c) => c.path === '/integrations/github/pull-requests')
    expect(pr?.body).toMatchObject({ project_id: 'p1', path: 'README.md', base_sha: 'abc', content: PROPOSED, title: 'Mention the rollout', ai_model: 'nvidia/nemotron' })
  })
  it('keeps the proposal when the file changed upstream instead of opening a stale pull request', async () => {
    const user = userEvent.setup()
    const calls: Call[] = []
    renderWithApp(<AiChange projectId="p1" />, { handler: handler(calls, 409) })
    await screen.findByRole('option', { name: 'README.md' })
    await user.selectOptions(screen.getByLabelText('File'), 'README.md')
    await user.type(screen.getByLabelText('What should change'), 'Mention the rollout')
    await user.click(screen.getByRole('button', { name: /Propose change/ }))
    await screen.findByTestId('diff')
    await user.click(screen.getByRole('button', { name: /Open pull request/ }))
    await waitFor(() => expect(calls.filter((c) => c.path === '/integrations/github/pull-requests')).toHaveLength(1))
    expect(screen.queryByRole('link', { name: /Open on GitHub/ })).not.toBeInTheDocument()
    expect(screen.getByRole('button', { name: /Open pull request/ })).toBeInTheDocument()
  })
})
