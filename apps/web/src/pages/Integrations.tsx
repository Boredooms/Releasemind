import { useState } from 'react'
import { Link } from 'react-router-dom'
import { toast } from 'sonner'
import { ExternalLink, Flag, GitBranch, RefreshCw } from 'lucide-react'
import { PageHeader } from '@/components/PageHeader'
import { QueryBoundary } from '@/components/QueryBoundary'
import { ProjectSelect, useProjectChoice } from '@/components/ProjectPicker'
import { EmptyState, ErrorState, LoadingState } from '@/components/states'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardBody, CardHeader, CardTitle } from '@/components/ui/card'
import { Input } from '@/components/ui/input'
import { Field } from '@/components/ui/label'
import { Table, Td, Th, Tr } from '@/components/ui/table'
import { ApiError } from '@/lib/api'
import { humanize, maskTail, relativeTime } from '@/lib/format'
import { GithubMark } from '@/pages/marketing/GithubMark'
import { AiChange } from '@/components/AiChange'
import {
  useConnectFlagsmith, useDisconnect, useFlagsmithStatus, useGithubStatus, useInventory, useProvision, usePulls, useRepositories, useSetMapping, useSetRepository, useTestFlagsmith,
  type GithubStatus, type IntegrationView,
} from '@/lib/integration-queries'
import { useIntegrations } from '@/lib/queries'

const errText = (e: unknown, fallback: string) => {
  if (!(e instanceof ApiError)) return fallback
  const more = e.details?.map((d) => d.issue).filter(Boolean).join(', ')
  return more ? `${e.message} ${more}` : e.message
}

export function Integrations() {
  const q = useIntegrations()
  return (
    <>
      <PageHeader title="Integrations" eyebrow="Admin" description="Provider connections. Credentials are encrypted at rest and never shown after saving." />
      <div className="mb-6 grid gap-3 sm:grid-cols-2">
        <Link to="/app/integrations/flagsmith" className="group">
          <Card className="p-4 transition-colors duration-base ease-out group-hover:border-border-strong">
            <div className="flex items-center gap-3"><Flag className="size-5 text-text-muted" aria-hidden /><div><p className="text-h3">Flagsmith</p><p className="text-small text-text-faint">Feature state and targeting</p></div></div>
          </Card>
        </Link>
        <Link to="/app/integrations/github" className="group">
          <Card className="p-4 transition-colors duration-base ease-out group-hover:border-border-strong">
            <div className="flex items-center gap-3"><GitBranch className="size-5 text-text-muted" aria-hidden /><div><p className="text-h3">GitHub App</p><p className="text-small text-text-faint">Pull requests, checks, workflow runs</p></div></div>
          </Card>
        </Link>
      </div>
      <Card>
        <CardHeader><CardTitle>Connected</CardTitle></CardHeader>
        <QueryBoundary query={q} empty={<EmptyState title="Nothing connected yet">Connect Flagsmith to map features to releases.</EmptyState>} rows={3}>
          {(items) => (
            <Table>
              <thead><tr><Th>Provider</Th><Th>Status</Th><Th>External</Th><Th>Credential</Th><Th>Checked</Th></tr></thead>
              <tbody>
                {items.map((i) => (
                  <Tr key={i.id}>
                    <Td className="font-medium">{humanize(i.provider)}</Td>
                    <Td><StatusTone status={i.status} /></Td>
                    <Td className="font-mono text-small text-text-muted">{[i.external_account, i.external_project_id, i.external_environment].filter(Boolean).join(' · ') || '—'}</Td>
                    <Td className="font-mono text-small text-text-muted">{i.credential_prefix ? maskTail(i.credential_prefix) : i.provider === 'github' ? 'app key (server)' : '—'}</Td>
                    <Td className="text-text-muted">{i.last_checked_at ? relativeTime(i.last_checked_at) : 'never'}</Td>
                  </Tr>
                ))}
              </tbody>
            </Table>
          )}
        </QueryBoundary>
      </Card>
    </>
  )
}

function StatusTone({ status }: { status: string }) {
  return <Badge tone={status === 'connected' ? 'success' : status === 'drift' || status === 'unreachable' ? 'warning' : 'danger'}>{humanize(status)}</Badge>
}

function ConnectFlagsmithForm({ projectId }: { projectId: string }) {
  const [token, setToken] = useState('')
  const [environment, setEnvironment] = useState('Development')
  const [fsProject, setFsProject] = useState('')
  const connect = useConnectFlagsmith()
  async function submit(e: React.FormEvent) {
    e.preventDefault()
    try {
      const r = await connect.mutateAsync({ project_id: projectId, token: token.trim(), environment: environment.trim(), flagsmith_project_id: fsProject ? Number(fsProject) : undefined })
      setToken('')
      toast.success(`Connected to ${String(r.integration.metadata.flagsmith_project_name ?? 'Flagsmith')} · ${r.integration.external_environment}`)
    } catch (err) {
      toast.error(errText(err, 'Could not connect Flagsmith'))
    }
  }
  return (
    <form onSubmit={submit} className="space-y-4" noValidate>
      <Field label="Organisation API key" htmlFor="fs-token" hint="From Flagsmith → Organisation settings → API keys. Verified with a live read, then encrypted. Never shown again.">
        <Input id="fs-token" type="password" autoComplete="off" value={token} onChange={(e) => setToken(e.target.value)} />
      </Field>
      <div className="grid gap-4 sm:grid-cols-2">
        <Field label="Environment" htmlFor="fs-env" hint="Name as shown in Flagsmith.">
          <Input id="fs-env" value={environment} onChange={(e) => setEnvironment(e.target.value)} />
        </Field>
        <Field label="Flagsmith project id (optional)" htmlFor="fs-proj" hint="Needed only when the key sees more than one project.">
          <Input id="fs-proj" inputMode="numeric" className="font-mono" value={fsProject} onChange={(e) => setFsProject(e.target.value.replace(/\D/g, ''))} />
        </Field>
      </div>
      <Button type="submit" variant="primary" disabled={token.trim().length < 8 || !environment.trim() || connect.isPending}>{connect.isPending ? 'Verifying with Flagsmith…' : 'Verify and connect'}</Button>
    </form>
  )
}

function ProvisionPanel({ projectId }: { projectId: string }) {
  const [feature, setFeature] = useState('release_payment_v2')
  const [segment, setSegment] = useState('payment_v2_canary')
  const provision = useProvision(projectId)
  const run = () =>
    provision.mutate({ feature_key: feature.trim(), segment_key: segment.trim(), initial_percentage: 1 }, {
      onSuccess: (r) => toast[r.verified ? 'success' : 'error'](r.verified ? `Verified in ${r.environment}: feature ${r.feature.created ? 'created' : 'found'}, segment ${r.segment.created ? 'created' : 'found'} at ${r.segment.split_percentage ?? '?'}%` : 'Provisioned, but the read-back did not confirm the override'),
      onError: (e) => toast.error(errText(e, 'Provisioning failed')),
    })
  return (
    <div className="space-y-3">
      <div className="grid gap-4 sm:grid-cols-2">
        <Field label="Feature key" htmlFor="pv-feature"><Input id="pv-feature" className="font-mono" value={feature} onChange={(e) => setFeature(e.target.value)} /></Field>
        <Field label="Segment key" htmlFor="pv-segment"><Input id="pv-segment" className="font-mono" value={segment} onChange={(e) => setSegment(e.target.value)} /></Field>
      </div>
      <p className="text-small text-text-faint">Creates the feature, a percentage-split segment at 1 % and an enabled segment override if they are missing, then reads them back. Existing objects are left as they are.</p>
      <Button onClick={run} disabled={provision.isPending}>{provision.isPending ? 'Provisioning…' : 'Provision and verify'}</Button>
    </div>
  )
}

export function MappingPanel({ projectId, integration }: { projectId: string; integration: IntegrationView }) {
  const [metric, setMetric] = useState('payment.failed')
  const save = useSetMapping(projectId)
  return (
    <div className="space-y-3">
      <Field label="Business failure event" htmlFor="map-metric" hint="The event type that means a failed payment, for example payment.failed. Events sharing its prefix (payment.*) form the denominator. Without it, payment failure rate stays unknown.">
        <Input id="map-metric" className="font-mono" value={metric} onChange={(e) => setMetric(e.target.value)} />
      </Field>
      <Button
        disabled={save.isPending}
        onClick={() => save.mutate({ flagsmith_project_id: integration.external_project_id ? Number(integration.external_project_id) : null, flagsmith_environment: integration.external_environment, business_metric: metric.trim() || null }, {
          onSuccess: () => toast.success('Mapping saved'),
          onError: (e) => toast.error(errText(e, 'Could not save the mapping')),
        })}
      >
        Save mapping
      </Button>
    </div>
  )
}

export function FlagsmithIntegration() {
  const { projects, project, choose } = useProjectChoice()
  const status = useFlagsmithStatus(project?.id ?? null)
  const connected = !!status.data?.connected
  const inventory = useInventory(project?.id ?? null, connected)
  const test = useTestFlagsmith()
  const disconnect = useDisconnect()
  const i = status.data?.integration
  return (
    <>
      <PageHeader title="Flagsmith connection" eyebrow="Integrations" description="Feature state and targeting stay in Flagsmith. ReleaseMind reads and verifies; every write is followed by a read-back." actions={project && <ProjectSelect value={project.id} options={projects.data ?? []} onChange={choose} />} />
      {projects.isPending ? <LoadingState /> : projects.isError ? <ErrorState error={projects.error} onRetry={() => projects.refetch()} /> : !project ? (
        <Card><EmptyState title="Create a project first" action={<Button asChild><Link to="/app/projects">Projects</Link></Button>}>Flagsmith is connected per project.</EmptyState></Card>
      ) : status.isPending ? <LoadingState /> : status.isError ? <ErrorState error={status.error} onRetry={() => status.refetch()} /> : !connected || !i ? (
        <Card><CardHeader><CardTitle>Connect {project.name}</CardTitle></CardHeader><CardBody><ConnectFlagsmithForm projectId={project.id} /></CardBody></Card>
      ) : (
        <div className="space-y-4">
          <Card>
            <CardHeader><CardTitle>Connection</CardTitle></CardHeader>
            <CardBody>
              <dl className="grid gap-5 sm:grid-cols-5">
                <div><dt className="label-micro">Status</dt><dd className="mt-1" data-testid="fs-status"><StatusTone status={i.status} /></dd></div>
                <div><dt className="label-micro">Flagsmith project</dt><dd className="mt-1">{String(i.metadata.flagsmith_project_name ?? '—')} <span className="font-mono text-small text-text-faint">#{i.external_project_id}</span></dd></div>
                <div><dt className="label-micro">Environment</dt><dd className="mt-1">{i.external_environment}{i.metadata.use_v2_feature_versioning ? <Badge className="ml-2">v2 versioning</Badge> : null}</dd></div>
                <div><dt className="label-micro">Key</dt><dd className="mt-1 font-mono text-small">{maskTail(i.credential_prefix)}</dd></div>
                <div><dt className="label-micro">Last checked</dt><dd className="mt-1">{i.last_checked_at ? relativeTime(i.last_checked_at) : 'never'}{i.last_error_class && <p className="text-small text-danger">{humanize(i.last_error_class)}</p>}</dd></div>
              </dl>
              <div className="mt-5 flex gap-2">
                <Button onClick={() => test.mutate(project.id, { onSuccess: (r) => toast[r.ok ? 'success' : 'error'](r.ok ? `Live read OK: ${r.features} features, ${r.segments} segments` : `Check failed: ${humanize(r.status)}`), onError: (e) => toast.error(errText(e, 'Test failed')) })} disabled={test.isPending}>
                  <RefreshCw className="size-4" aria-hidden /> {test.isPending ? 'Testing…' : 'Test connection'}
                </Button>
                <Button variant="danger" disabled={disconnect.isPending} onClick={() => { if (confirm('Disconnect Flagsmith? Running releases that depend on it are paused.')) disconnect.mutate(i.id, { onSuccess: (r) => toast.success(`Disconnected. ${r.paused_releases} release(s) paused.`), onError: (e) => toast.error(errText(e, 'Could not disconnect')) }) }}>Disconnect</Button>
              </div>
            </CardBody>
          </Card>
          <div className="grid gap-4 lg:grid-cols-2">
            <Card><CardHeader><CardTitle>Provision rollout objects</CardTitle></CardHeader><CardBody><ProvisionPanel projectId={project.id} /></CardBody></Card>
            <Card><CardHeader><CardTitle>Project mapping</CardTitle></CardHeader><CardBody><MappingPanel projectId={project.id} integration={i} /></CardBody></Card>
          </div>
          <Card>
            <CardHeader><CardTitle>Live inventory · {inventory.data?.environment ?? i.external_environment}</CardTitle></CardHeader>
            <QueryBoundary query={inventory} isEmpty={(d) => d.features.length === 0 && d.segments.length === 0} empty={<EmptyState title="No features or segments yet">Provision the rollout objects above.</EmptyState>}>
              {(d) => (
                <div className="grid gap-0 lg:grid-cols-2">
                  <Table>
                    <thead><tr><Th>Feature</Th><Th>Default</Th></tr></thead>
                    <tbody>{d.features.map((f) => <Tr key={f.id}><Td className="font-mono">{f.name}</Td><Td>{f.default_enabled ? <Badge tone="strong">on</Badge> : <Badge>off</Badge>}</Td></Tr>)}</tbody>
                  </Table>
                  <Table>
                    <thead><tr><Th>Segment</Th><Th>Split</Th></tr></thead>
                    <tbody>{d.segments.map((g) => <Tr key={g.id}><Td className="font-mono">{g.name}</Td><Td className="tabular">{g.split_percentage == null ? 'not a split' : `${g.split_percentage}%`}</Td></Tr>)}</tbody>
                  </Table>
                </div>
              )}
            </QueryBoundary>
          </Card>
        </div>
      )}
    </>
  )
}

/** Pick from the repositories the GitHub App can actually see; type one only when the app sees none. */
export function RepositoryForm({ projectId, current, configured }: { projectId: string; current: string | null; configured: boolean }) {
  const [repo, setRepo] = useState(current ?? '')
  const save = useSetRepository(projectId)
  const repos = useRepositories(configured)
  const valid = /^[\w.-]+\/[\w.-]+$/.test(repo.trim())
  const list = repos.data?.items ?? []
  return (
    <form
      className="flex flex-wrap items-end gap-2"
      onSubmit={(e) => { e.preventDefault(); save.mutate(repo.trim() || null, { onSuccess: () => toast.success('Repository saved'), onError: (err) => toast.error(errText(err, 'Could not save')) }) }}
    >
      <div className="min-w-72 flex-1">
        {list.length > 0 ? (
          <Field label="Repository" htmlFor="gh-repo" hint={`${list.length} repositor${list.length === 1 ? 'y' : 'ies'} visible to ${repos.data?.app.name ?? 'the GitHub App'}. Webhooks for the chosen one enrich this project's open release.`}>
            <select id="gh-repo" className="h-9 w-full rounded-lg border border-input bg-background px-3 font-mono text-body" value={repo} onChange={(e) => setRepo(e.target.value)}>
              <option value="">Choose a repository</option>
              {list.map((r) => <option key={r.full_name} value={r.full_name}>{r.full_name}{r.private ? ' (private)' : ''}</option>)}
            </select>
          </Field>
        ) : (
          <Field label="Repository" htmlFor="gh-repo" hint={configured && repos.isPending ? 'Loading repositories the app can see…' : 'owner/name. Install the app on a repository to pick it from a list.'}>
            <Input id="gh-repo" className="font-mono" placeholder="owner/name" value={repo} onChange={(e) => setRepo(e.target.value)} />
          </Field>
        )}
      </div>
      <Button type="submit" disabled={!valid || save.isPending || repo.trim() === current}>Save</Button>
    </form>
  )
}

export function GithubPanel({ s }: { s: GithubStatus }) {
  if (!s.configured) {
    return (
      <EmptyState title="GitHub App is not configured on the server">
        Set <code className="font-mono">{(s.missing ?? []).join(', ')}</code> for the control-plane, then reload.
      </EmptyState>
    )
  }
  return (
    <dl className="grid gap-5 sm:grid-cols-4">
      <div><dt className="label-micro">App</dt><dd className="mt-1">{s.app?.name ?? '—'} <span className="font-mono text-small text-text-faint">{s.app?.slug}</span></dd></div>
      <div><dt className="label-micro">Repository</dt><dd className="mt-1 font-mono">{s.repository ?? 'not set'}</dd></div>
      <div><dt className="label-micro">Installed</dt><dd className="mt-1" data-testid="gh-installed">{s.installed ? <Badge tone="success">installed</Badge> : <Badge tone="warning">{s.repository ? 'not installed' : 'set a repository'}</Badge>}</dd></div>
      <div><dt className="label-micro">Installation</dt><dd className="mt-1 text-small text-text-muted">{s.installation ? `${s.installation.account} · ${s.installation.repository_selection} · ${s.installation.events.length} events` : '—'}</dd></div>
    </dl>
  )
}

export function GithubIntegration() {
  const { projects, project, choose } = useProjectChoice()
  const status = useGithubStatus(project?.id ?? null)
  const pulls = usePulls(project?.id ?? null, !!status.data?.installed)
  return (
    <>
      <PageHeader title="GitHub connection" eyebrow="Integrations" description="GitHub App with signed webhooks. Pull requests, checks and workflow runs are linked to the project's open release." actions={project && <ProjectSelect value={project.id} options={projects.data ?? []} onChange={choose} />} />
      {projects.isPending ? <LoadingState /> : projects.isError ? <ErrorState error={projects.error} onRetry={() => projects.refetch()} /> : !project ? (
        <Card><EmptyState title="Create a project first">The repository is set per project.</EmptyState></Card>
      ) : (
        <div className="space-y-4">
          <Card>
            <CardHeader><CardTitle>Status</CardTitle></CardHeader>
            <CardBody className="space-y-5">
              <QueryBoundary query={status}>{(s) => <GithubPanel s={s} />}</QueryBoundary>
              <RepositoryForm key={project.id + (status.data?.repository ?? '')} projectId={project.id} current={status.data?.repository ?? project.repository_full_name} configured={!!status.data?.configured} />
              {status.data?.configured && status.data.repository && !status.data.installed && status.data.app?.slug && (
                <Button asChild variant="primary"><a href={`https://github.com/apps/${status.data.app.slug}/installations/new`} target="_blank" rel="noreferrer"><GithubMark /> Install the GitHub App <ExternalLink className="size-4" aria-hidden /></a></Button>
              )}
            </CardBody>
          </Card>
          {status.data?.installed && <AiChange projectId={project.id} />}
          {status.data?.installed && (
            <Card>
              <CardHeader><CardTitle>Open and recent pull requests · {pulls.data?.repository ?? status.data.repository}</CardTitle></CardHeader>
              <QueryBoundary query={pulls} isEmpty={(d) => d.items.length === 0} empty={<EmptyState title="No pull requests">Open a pull request in the repository; it appears here and is linked to the open release when the webhook arrives.</EmptyState>}>
                {(d) => (
                  <Table>
                    <thead><tr><Th>Pull request</Th><Th>State</Th><Th>CI</Th><Th>Checks</Th><Th>Updated</Th></tr></thead>
                    <tbody>
                      {d.items.map((p) => (
                        <Tr key={p.number}>
                          <Td><a className="font-medium hover:underline" href={p.url} target="_blank" rel="noreferrer">#{p.number} {p.title}</a><p className="font-mono text-small text-text-faint">{p.branch} · {p.head_sha.slice(0, 7)} · {p.author}</p></Td>
                          <Td><Badge tone={p.state === 'open' ? 'strong' : 'neutral'}>{p.state}</Badge></Td>
                          <Td><CiBadge status={p.ci_status} /></Td>
                          <Td className="text-small text-text-muted">{p.checks.length + p.workflow_runs.length === 0 ? 'none reported' : [...p.checks, ...p.workflow_runs].map((c) => `${c.name}: ${c.conclusion ?? c.status}`).join(', ')}</Td>
                          <Td className="text-text-muted">{relativeTime(p.updated_at)}</Td>
                        </Tr>
                      ))}
                    </tbody>
                  </Table>
                )}
              </QueryBoundary>
            </Card>
          )}
        </div>
      )}
    </>
  )
}

export function CiBadge({ status }: { status: string | null | undefined }) {
  if (status === 'success') return <Badge tone="success">success</Badge>
  if (status === 'failure') return <Badge tone="danger">failure</Badge>
  if (status === 'pending') return <Badge tone="warning">pending</Badge>
  return <Badge tone="unknown">{status ?? 'unknown'}</Badge>
}
