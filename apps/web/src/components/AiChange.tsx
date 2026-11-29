import { useMemo, useState } from 'react'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { motion, useReducedMotion } from 'motion/react'
import { ExternalLink, GitPullRequestArrow, Sparkles } from 'lucide-react'
import { toast } from 'sonner'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardBody, CardHeader, CardTitle } from '@/components/ui/card'
import { Input, Textarea } from '@/components/ui/input'
import { Field } from '@/components/ui/label'
import { ApiError, useApi } from '@/lib/api'
import { diffLines, diffStats, hunks } from '@/lib/diff'
import { useOrgReady } from '@/lib/queries'
import { useUi } from '@/stores/ui'

interface Proposal {
  repository: string; branch: string; path: string; base_sha: string; original: string; proposed: string; changed: boolean
  model: string; usage: { total_tokens: number; latency_ms: number }
}
interface Opened { number: number; url: string; branch: string; path: string }

/** The reviewed diff. Additions and removals are marked by sign as well as colour. */
export function DiffView({ before, after }: { before: string; after: string }) {
  const lines = useMemo(() => diffLines(before, after), [before, after])
  const shown = useMemo(() => hunks(lines), [lines])
  const s = diffStats(lines)
  return (
    <div className="overflow-hidden rounded-xl border border-border">
      <div className="flex items-center gap-3 border-b border-border bg-[var(--surface)] px-4 py-2 font-mono text-small">
        <span className="text-[var(--success)]">+{s.added}</span><span className="text-[var(--destructive)]">−{s.removed}</span>
      </div>
      <pre className="max-h-[28rem] overflow-auto bg-background py-2 font-mono text-[12.5px] leading-5" data-testid="diff">
        {shown.map((l, i) =>
          l.kind === 'skip' ? (
            <div key={i} className="px-4 py-1 text-text-faint">··· {l.count} unchanged line{l.count === 1 ? '' : 's'}</div>
          ) : (
            <div key={i} data-kind={l.kind} className={l.kind === 'add' ? 'bg-[color-mix(in_oklab,var(--success)_12%,transparent)]' : l.kind === 'del' ? 'bg-[color-mix(in_oklab,var(--destructive)_12%,transparent)]' : ''}>
              <span className="inline-block w-10 select-none pr-2 text-right text-text-faint">{l.kind === 'add' ? '' : l.a}</span>
              <span className="inline-block w-10 select-none pr-2 text-right text-text-faint">{l.kind === 'del' ? '' : l.b}</span>
              <span className={l.kind === 'add' ? 'text-[var(--success)]' : l.kind === 'del' ? 'text-[var(--destructive)]' : 'text-muted-foreground'}>{l.kind === 'add' ? '+ ' : l.kind === 'del' ? '− ' : '  '}{l.text}</span>
            </div>
          ),
        )}
      </pre>
    </div>
  )
}

/**
 * Describe a change to one file; the model proposes it; you review the diff; you open the pull request.
 * Nothing touches the repository before "Open pull request", and nothing is ever merged from here.
 */
export function AiChange({ projectId }: { projectId: string }) {
  const api = useApi()
  const qc = useQueryClient()
  const org = useUi((s) => s.activeOrgId)
  const ready = useOrgReady()
  const reduce = useReducedMotion()
  const [path, setPath] = useState('')
  const [instruction, setInstruction] = useState('')
  const [title, setTitle] = useState('')
  const [opened, setOpened] = useState<Opened | null>(null)
  const files = useQuery({
    queryKey: ['github-files', org, projectId],
    queryFn: () => api.get<{ repository: string; branch: string; items: { path: string; size: number }[] }>(`/integrations/github/files?project_id=${projectId}`),
    enabled: ready,
    retry: false,
  })
  const propose = useMutation({
    mutationFn: () => api.post<Proposal>('/integrations/github/ai-edit', { project_id: projectId, path, instruction: instruction.trim() }),
    onSuccess: (p) => { setOpened(null); setTitle(instruction.trim().split('\n')[0].slice(0, 100)); if (!p.changed) toast.message('The model returned the file unchanged. Try a more specific instruction.') },
    onError: (e) => toast.error(e instanceof ApiError ? e.message : 'Could not propose a change'),
  })
  const open = useMutation({
    mutationFn: (p: Proposal) => api.post<Opened>('/integrations/github/pull-requests', { project_id: projectId, path: p.path, base_sha: p.base_sha, content: p.proposed, title: title.trim(), instruction: instruction.trim(), ai_model: p.model }),
    onSuccess: (o) => {
      setOpened(o)
      toast.success(`Opened pull request #${o.number}`)
      for (const k of ['github-pulls', 'audit', 'release-changes']) qc.invalidateQueries({ queryKey: [k] })
    },
    onError: (e) => toast.error(e instanceof ApiError ? e.message : 'Could not open the pull request'),
  })
  const p = propose.data
  return (
    <Card>
      <CardHeader>
        <CardTitle className="flex items-center gap-2"><Sparkles className="size-4 text-muted-foreground" aria-hidden /> Change with AI</CardTitle>
        {files.data && <span className="font-mono text-small text-text-faint">{files.data.repository} · {files.data.branch}</span>}
      </CardHeader>
      <CardBody className="space-y-5">
        {files.isError ? (
          <p className="text-body text-danger">{files.error instanceof ApiError ? files.error.message : 'Could not list repository files.'}</p>
        ) : (
          <form className="grid gap-4 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.4fr)]" onSubmit={(e) => { e.preventDefault(); propose.mutate() }}>
            <Field label="File" htmlFor="ai-file" hint={files.isPending ? 'Reading the repository…' : `${files.data?.items.length ?? 0} text files up to 40 KB`}>
              <select id="ai-file" className="h-9 w-full rounded-lg border border-input bg-background px-3 font-mono text-body" value={path} onChange={(e) => setPath(e.target.value)} disabled={files.isPending}>
                <option value="">Choose a file</option>
                {files.data?.items.map((f) => <option key={f.path} value={f.path}>{f.path}</option>)}
              </select>
            </Field>
            <Field label="What should change" htmlFor="ai-instruction" hint="Plain language. The model edits only this file.">
              <Textarea id="ai-instruction" value={instruction} onChange={(e) => setInstruction(e.target.value)} placeholder="Add a short section explaining how Payment Engine V2 is rolled out with ReleaseMind" className="min-h-20" />
            </Field>
            <div className="lg:col-span-2">
              <Button type="submit" variant="primary" loading={propose.isPending} disabled={!path || instruction.trim().length < 4}>
                <Sparkles className="size-4" aria-hidden /> {propose.isPending ? 'Writing the change…' : 'Propose change'}
              </Button>
            </div>
          </form>
        )}
        {p && (
          <motion.div initial={reduce ? false : { opacity: 0, y: 6 }} animate={{ opacity: 1, y: 0 }} transition={{ duration: 0.22, ease: [0.23, 1, 0.32, 1] }} className="space-y-4">
            <div className="flex flex-wrap items-center gap-2 text-small text-text-faint">
              <Badge tone="warning">AI-proposed · review before opening</Badge>
              <span className="font-mono">{p.model}</span>
              <span>· {p.usage.total_tokens} tokens · {p.usage.latency_ms} ms · <span className="font-mono">{p.path}</span></span>
            </div>
            <DiffView before={p.original} after={p.proposed} />
            {opened ? (
              <div className="flex flex-wrap items-center gap-3 rounded-xl border border-border bg-[var(--surface)] px-4 py-3">
                <GitPullRequestArrow className="size-4 text-[var(--success)]" aria-hidden />
                <span>Pull request <span className="font-mono">#{opened.number}</span> opened on <span className="font-mono">{opened.branch}</span>. Review and merge it on GitHub.</span>
                <Button asChild size="sm" variant="secondary"><a href={opened.url} target="_blank" rel="noreferrer">Open on GitHub <ExternalLink className="size-3.5" aria-hidden /></a></Button>
              </div>
            ) : (
              <div className="flex flex-wrap items-end gap-3">
                <div className="min-w-72 flex-1"><Field label="Pull request title" htmlFor="ai-title"><Input id="ai-title" value={title} onChange={(e) => setTitle(e.target.value)} /></Field></div>
                <Button variant="primary" loading={open.isPending} disabled={!p.changed || title.trim().length < 3} onClick={() => open.mutate(p)}>
                  <GitPullRequestArrow className="size-4" aria-hidden /> Open pull request
                </Button>
              </div>
            )}
          </motion.div>
        )}
      </CardBody>
    </Card>
  )
}
