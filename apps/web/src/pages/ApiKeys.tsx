import { useEffect, useMemo, useState } from 'react'
import { toast } from 'sonner'
import { Copy, KeyRound, Plus } from 'lucide-react'
import { PageHeader } from '@/components/PageHeader'
import { QueryBoundary } from '@/components/QueryBoundary'
import { EmptyState, ErrorState, ForbiddenState, LoadingState } from '@/components/states'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardBody, CardHeader, CardTitle } from '@/components/ui/card'
import { Dialog, DialogClose, DialogContent, DialogTrigger } from '@/components/ui/dialog'
import { Input } from '@/components/ui/input'
import { Field } from '@/components/ui/label'
import { Table, Td, Th, Tr } from '@/components/ui/table'
import { ApiError } from '@/lib/api'
import { useApiKeys, useCreateApiKey, useRevokeApiKey, type ApiKeyRow, type CreatedApiKey } from '@/lib/admin-queries'
import { absoluteTime, relativeTime } from '@/lib/format'
import { useAudit, useMe, useProjects } from '@/lib/queries'
import type { AuditEntry } from '@/lib/types'
import { useUi } from '@/stores/ui'

/** Audit rows carry the internal user id; name it for the reader without inventing anything. */
export function actorName(a: AuditEntry, me: { id: string; email: string; name: string | null } | undefined): string {
  if (a.actor_label) return a.actor_label
  if (me && a.actor_id === me.id) return `You (${me.name ?? me.email})`
  return a.actor_type === 'user' && a.actor_id ? `user ${a.actor_id.slice(-6)}` : a.actor_type
}
export function keyState(k: ApiKeyRow): 'active' | 'revoked' {
  return k.revoked_at ? 'revoked' : 'active'
}

/** Who created or revoked a key and when, from the audit log. The key id is the audit subject. */
export function auditFor(keyId: string, audit: AuditEntry[] | undefined, action: 'apikey.created' | 'apikey.revoked') {
  return audit?.find((a) => a.subject_id === keyId && a.action === action)
}

function CreateKeyDialog({ projectId, onCreated }: { projectId: string; onCreated: (c: CreatedApiKey) => void }) {
  const [open, setOpen] = useState(false)
  const [name, setName] = useState('')
  const create = useCreateApiKey(projectId)
  const invalid = name.trim().length < 2 || name.trim().length > 80
  async function submit(e: React.FormEvent) {
    e.preventDefault()
    try {
      const c = await create.mutateAsync(name.trim())
      setName('')
      setOpen(false)
      onCreated(c)
    } catch (err) {
      toast.error(err instanceof ApiError ? err.message : 'Could not create the key')
    }
  }
  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogTrigger asChild>
        <Button variant="primary"><Plus className="size-4" aria-hidden /> New key</Button>
      </DialogTrigger>
      <DialogContent title="New API key" description="Used by your services to send telemetry to this project.">
        <form onSubmit={submit} className="space-y-4" noValidate>
          <Field label="Name" htmlFor="key-name" hint="2 to 80 characters, for example payments-api-prod.">
            <Input id="key-name" value={name} onChange={(e) => setName(e.target.value)} autoFocus />
          </Field>
          <Button type="submit" variant="primary" disabled={invalid || create.isPending}>{create.isPending ? 'Creating…' : 'Create key'}</Button>
        </form>
      </DialogContent>
    </Dialog>
  )
}

/** The only place the full secret ever renders. It is held in component state and dropped on close. */
export function SecretOnce({ created, onClose }: { created: CreatedApiKey; onClose: () => void }) {
  async function copy() {
    try {
      await navigator.clipboard.writeText(created.secret)
      toast.success('Copied')
    } catch {
      toast.error('Could not copy. Select the key and copy it manually.')
    }
  }
  return (
    <Card role="alert" aria-label="New API key" className="border-warning/40">
      <CardHeader><CardTitle>Copy your key now: {created.key.name}</CardTitle></CardHeader>
      <CardBody className="space-y-3">
        <p className="text-small text-text-muted">This is the only time the full key is shown. ReleaseMind stores only a hash and the prefix. If you lose it, revoke it and create another.</p>
        <div className="flex items-center gap-2">
          <code data-testid="secret" className="flex-1 select-all overflow-x-auto rounded-md border border-border-strong bg-bg-base px-3 py-2 font-mono text-small text-text">{created.secret}</code>
          <Button variant="secondary" onClick={copy}><Copy className="size-4" aria-hidden /> Copy</Button>
        </div>
        <Button variant="ghost" onClick={onClose}>I have stored it</Button>
      </CardBody>
    </Card>
  )
}

function RevokeButton({ projectId, k }: { projectId: string; k: ApiKeyRow }) {
  const revoke = useRevokeApiKey(projectId)
  return (
    <Dialog>
      <DialogTrigger asChild><Button variant="danger" size="sm">Revoke</Button></DialogTrigger>
      <DialogContent title={`Revoke ${k.name}?`} description="Services using this key stop being accepted on their next request. This cannot be undone.">
        <div className="flex gap-2">
          <DialogClose asChild>
            <Button
              variant="danger"
              disabled={revoke.isPending}
              onClick={() => revoke.mutate(k.id, { onSuccess: () => toast.success('Key revoked'), onError: (e) => toast.error(e instanceof ApiError ? e.message : 'Could not revoke') })}
            >
              Revoke key
            </Button>
          </DialogClose>
          <DialogClose asChild><Button variant="ghost">Cancel</Button></DialogClose>
        </div>
      </DialogContent>
    </Dialog>
  )
}

export function ApiKeys() {
  const me = useMe()
  const org = useUi((s) => s.activeOrgId)
  const projects = useProjects()
  const [chosen, setChosen] = useState<string | null>(null)
  const [created, setCreated] = useState<CreatedApiKey | null>(null)
  const projectId = chosen ?? projects.data?.[0]?.id ?? null
  const keys = useApiKeys(projectId)
  const audit = useAudit(!!projectId)
  const can = me.data?.organizations.find((o) => o.id === org)?.permissions.includes('apikey:manage')
  useEffect(() => setCreated(null), [projectId])
  const sorted = useMemo(() => keys.data ?? [], [keys.data])

  if (me.data && !can) return <><PageHeader title="API keys" eyebrow="Admin" /><Card><ForbiddenState permission="apikey:manage" /></Card></>
  return (
    <>
      <PageHeader
        title="API keys"
        eyebrow="Admin"
        description="Project-scoped keys for telemetry ingest. A key is shown once and stored only as a hash."
        actions={projectId ? <CreateKeyDialog projectId={projectId} onCreated={setCreated} /> : undefined}
      />
      {projects.isPending ? <LoadingState /> : projects.isError ? <ErrorState error={projects.error} onRetry={() => projects.refetch()} /> : !projects.data?.length ? (
        <Card><EmptyState title="Create a project first">API keys belong to a project.</EmptyState></Card>
      ) : (
        <div className="space-y-4">
          <div className="flex items-center gap-2">
            <label htmlFor="key-project" className="text-small text-text-muted">Project</label>
            <select id="key-project" className="h-8 rounded-md border border-border-strong bg-surface-raised px-2 text-body text-text" value={projectId ?? ''} onChange={(e) => setChosen(e.target.value)}>
              {projects.data.map((p) => <option key={p.id} value={p.id}>{p.name}</option>)}
            </select>
          </div>
          {created && <SecretOnce created={created} onClose={() => setCreated(null)} />}
          <Card>
            <QueryBoundary query={keys} empty={<EmptyState title="No API keys">Create a key to let a service send telemetry to this project.</EmptyState>}>
              {() => (
                <Table>
                  <thead><tr><Th>Key</Th><Th>Status</Th><Th>Last used</Th><Th>Created by</Th><Th>Revoked by</Th><Th><span className="sr-only">Actions</span></Th></tr></thead>
                  <tbody>
                    {sorted.map((k) => {
                      const made = auditFor(k.id, audit.data, 'apikey.created')
                      const gone = auditFor(k.id, audit.data, 'apikey.revoked')
                      return (
                        <Tr key={k.id}>
                          <Td>
                            <div className="flex items-center gap-2"><KeyRound className="size-4 text-text-faint" aria-hidden /><span className="font-medium text-text">{k.name}</span></div>
                            <p className="font-mono text-small text-text-faint">{k.prefix}…</p>
                          </Td>
                          <Td>{keyState(k) === 'active' ? <Badge tone="strong">active</Badge> : <Badge tone="danger">revoked</Badge>}</Td>
                          <Td className="text-text-muted">{k.last_used_at ? relativeTime(k.last_used_at) : 'never'}</Td>
                          <Td className="text-text-muted">
                            {audit.isPending ? '…' : made ? <>{actorName(made, me.data?.user)}<p className="text-small text-text-faint">{absoluteTime(made.occurred_at)}</p></> : <span title={absoluteTime(k.created_at)}>{absoluteTime(k.created_at)}</span>}
                          </Td>
                          <Td className="text-text-muted">
                            {k.revoked_at ? (gone ? <>{actorName(gone, me.data?.user)}<p className="text-small text-text-faint">{absoluteTime(gone.occurred_at)}</p></> : absoluteTime(k.revoked_at)) : '—'}
                          </Td>
                          <Td className="text-right">{keyState(k) === 'active' && <RevokeButton projectId={projectId!} k={k} />}</Td>
                        </Tr>
                      )
                    })}
                  </tbody>
                </Table>
              )}
            </QueryBoundary>
          </Card>
        </div>
      )}
    </>
  )
}
