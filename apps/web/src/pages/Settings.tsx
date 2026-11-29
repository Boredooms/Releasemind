import { Check, Minus } from 'lucide-react'
import { useUser } from '@clerk/react'
import { PageHeader } from '@/components/PageHeader'
import { NotConnected } from '@/components/states'
import { Badge } from '@/components/ui/badge'
import { Card, CardBody, CardHeader, CardTitle } from '@/components/ui/card'
import { Table, Td, Th, Tr } from '@/components/ui/table'
import { MATRIX, ROLES } from '@/lib/roles'
import { useMe } from '@/lib/queries'
import { QueryBoundary } from '@/components/QueryBoundary'
import { useUi } from '@/stores/ui'
import { useState } from 'react'
import { Input } from '@/components/ui/input'
import { toast } from 'sonner'
import { Button } from '@/components/ui/button'
import { ApiError } from '@/lib/api'
import { useOrganization, useUpdateOrganization } from '@/lib/admin-queries'

export function Settings() {
  const me = useMe()
  const org = useUi((s) => s.activeOrgId)
  return (
    <>
      <PageHeader title="Organisation settings" eyebrow="Admin" />
      <Card>
        <QueryBoundary query={me}>
          {(d) => {
            const o = d.organizations.find((x) => x.id === org)
            if (!o) return <NotConnected capability="Organisation" milestone="M1">Select an organisation first.</NotConnected>
            return (
              <CardBody>
                <dl className="grid gap-5 sm:grid-cols-3">
                  <div><dt className="label-micro">Name</dt><dd className="mt-1">{o.name}</dd></div>
                  <div><dt className="label-micro">Slug</dt><dd className="mt-1 font-mono">{o.slug}</dd></div>
                  <div><dt className="label-micro">Your role</dt><dd className="mt-1"><Badge tone="strong">{o.role.replace('_', ' ')}</Badge></dd></div>
                </dl>
                <SelfApproval orgId={o.id} canEdit={o.permissions.includes('org:update')} />
                <NotificationRecipients orgId={o.id} canEdit={o.permissions.includes('org:update')} />
              </CardBody>
            )
          }}
        </QueryBoundary>
      </Card>
    </>
  )
}

export function Profile() {
  const { user, isLoaded } = useUser()
  return (
    <>
      <PageHeader title="Profile" eyebrow="Account" description="Identity is managed by Clerk. ReleaseMind never accepts an email change from the client." />
      <Card>
        <CardBody>
          {!isLoaded ? <p className="text-text-muted">Loading…</p> : (
            <dl className="grid gap-5 sm:grid-cols-2">
              <div><dt className="label-micro">Name</dt><dd className="mt-1">{user?.fullName ?? '—'}</dd></div>
              <div><dt className="label-micro">Email</dt><dd className="mt-1">{user?.primaryEmailAddress?.emailAddress ?? '—'}</dd></div>
            </dl>
          )}
        </CardBody>
      </Card>
    </>
  )
}

export function Team() {
  return (
    <>
      <PageHeader title="Team" eyebrow="Admin" description="Members and invitations." />
      <Card><NotConnected capability="Team management" milestone="M2" endpoint="GET /api/v1/organizations/{id}/members" /></Card>
    </>
  )
}

export function Roles() {
  return (
    <>
      <PageHeader title="Roles and permissions" eyebrow="Admin" description="Enforced on the server for every request. This view is reference only." />
      <Card>
        <CardHeader><CardTitle>Permission matrix</CardTitle></CardHeader>
        <Table>
          <thead>
            <tr>
              <Th>Permission</Th>
              {ROLES.map((r) => <Th key={r} className="text-center">{r.replace('_', ' ')}</Th>)}
            </tr>
          </thead>
          <tbody>
            {MATRIX.map(([p, roles]) => (
              <Tr key={p}>
                <Td className="font-mono text-small">{p}</Td>
                {ROLES.map((r) => (
                  <Td key={r} className="text-center">
                    {roles.includes(r) ? <Check className="mx-auto size-4 text-text" aria-label="allowed" /> : <Minus className="mx-auto size-4 text-text-faint" aria-label="not allowed" />}
                  </Td>
                ))}
              </Tr>
            ))}
          </tbody>
        </Table>
      </Card>
    </>
  )
}
/** The switch the approval rule reads. Off by default; a single-owner organisation needs it to approve its own advances. */
export function SelfApproval({ orgId, canEdit }: { orgId: string; canEdit: boolean }) {
  const q = useOrganization(orgId)
  const update = useUpdateOrganization(orgId)
  const on = !!q.data?.settings.allow_self_approval
  return (
    <div className="mt-6 flex flex-wrap items-start justify-between gap-4 border-t border-border pt-5">
      <div className="max-w-xl">
        <p className="text-h3 text-text">Allow self-approval</p>
        <p className="mt-1 text-small text-text-muted">When off, the person who requested a stage advance cannot approve it. Turn it on only when the organisation has a single approver. Every change is audited.</p>
      </div>
      {q.isPending ? <span className="text-small text-text-faint">Loading…</span> : q.isError ? <span className="text-small text-danger">Could not load the setting</span> : (
        <div className="flex items-center gap-3">
          <span data-testid="self-approval" className={on ? 'text-warning' : 'text-text-muted'}>{on ? 'On' : 'Off'}</span>
          {canEdit && (
            <Button
              variant={on ? 'secondary' : 'primary'}
              disabled={update.isPending}
              onClick={() => update.mutate({ settings: { allow_self_approval: !on } }, { onSuccess: () => toast.success(on ? 'Self-approval turned off' : 'Self-approval turned on'), onError: (e) => toast.error(e instanceof ApiError ? e.message : 'Could not update') })}
            >
              {on ? 'Turn off' : 'Turn on'}
            </Button>
          )}
        </div>
      )}
    </div>
  )
}/** Parses a comma/newline separated list into trimmed, lower-cased, de-duplicated addresses. */
export function parseRecipients(raw: string): string[] {
  return [...new Set(raw.split(/[\s,;]+/).map((e) => e.trim().toLowerCase()).filter(Boolean))]
}
export const plausibleEmail = (e: string) => /^[^\s@]+@[^\s@.]+(\.[^\s@.]+)+$/.test(e)

/** Extra people emailed for every approval request, in addition to eligible approvers (ADR-027). */
export function NotificationRecipients({ orgId, canEdit }: { orgId: string; canEdit: boolean }) {
  const q = useOrganization(orgId)
  const update = useUpdateOrganization(orgId)
  const [draft, setDraft] = useState<string | null>(null)
  const current = q.data?.settings.approval_notification_emails ?? []
  const value = draft ?? current.join(', ')
  const list = parseRecipients(value)
  const invalid = list.filter((e) => !plausibleEmail(e))
  const tooMany = list.length > 5
  return (
    <div className="mt-6 border-t border-border pt-5">
      <p className="text-h3 text-text">Approval email recipients</p>
      <p className="mt-1 max-w-2xl text-small text-text-muted">Eligible approvers are always emailed when a stage waits for approval. Add up to 5 more addresses here, for example an on-call inbox. Emails are sent through Resend; delivery is shown on each approval.</p>
      {q.isPending ? <p className="mt-3 text-small text-text-faint">Loading…</p> : (
        <div className="mt-3 flex flex-wrap items-start gap-2">
          <div className="min-w-80 flex-1">
            <label htmlFor="notify-emails" className="sr-only">Approval email recipients</label>
            <Input id="notify-emails" placeholder="oncall@payflow.example" value={value} disabled={!canEdit} onChange={(e) => setDraft(e.target.value)} />
            {invalid.length > 0 && <p role="alert" className="mt-1 text-small text-danger">Not an email address: {invalid.join(', ')}</p>}
            {tooMany && <p role="alert" className="mt-1 text-small text-danger">At most 5 addresses.</p>}
          </div>
          {canEdit && (
            <Button
              disabled={draft === null || invalid.length > 0 || tooMany || update.isPending}
              onClick={() => update.mutate({ settings: { approval_notification_emails: list } }, { onSuccess: () => { setDraft(null); toast.success('Recipients saved') }, onError: (e) => toast.error(e instanceof ApiError ? e.message : 'Could not save') })}
            >
              Save recipients
            </Button>
          )}
        </div>
      )}
    </div>
  )
}