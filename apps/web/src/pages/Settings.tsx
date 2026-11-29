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
                <p className="mt-6 text-small text-text-faint">Editing organisation settings (self-approval, TTL defaults, retention) ships with the policy API.</p>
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

export function ApiKeys() {
  return (
    <>
      <PageHeader title="API keys" eyebrow="Admin" description="Project-scoped keys for telemetry ingest. A key is shown once and stored only as a hash." />
      <Card><NotConnected capability="API keys" milestone="M4" endpoint="POST /api/v1/projects/{id}/api-keys" /></Card>
    </>
  )
}
