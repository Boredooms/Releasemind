import { Link } from 'react-router-dom'
import { GitBranch, Flag } from 'lucide-react'
import { PageHeader } from '@/components/PageHeader'
import { QueryBoundary } from '@/components/QueryBoundary'
import { EmptyState, NotConnected } from '@/components/states'
import { Badge } from '@/components/ui/badge'
import { Card, CardBody, CardHeader, CardTitle } from '@/components/ui/card'
import { Table, Td, Th, Tr } from '@/components/ui/table'
import { humanize, maskTail, relativeTime } from '@/lib/format'
import { useIntegrations } from '@/lib/queries'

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
            <div className="flex items-center gap-3"><GitBranch className="size-5 text-text-muted" aria-hidden /><div><p className="text-h3">GitHub App</p><p className="text-small text-text-faint">Pull requests, checks, workflow runs (read-only)</p></div></div>
          </Card>
        </Link>
      </div>
      <Card>
        <CardHeader><CardTitle>Connected</CardTitle></CardHeader>
        <QueryBoundary query={q} empty={<EmptyState title="Nothing connected yet">Connect Flagsmith to map features to releases.</EmptyState>} rows={3}>
          {(items) => (
            <Table>
              <thead><tr><Th>Provider</Th><Th>Status</Th><Th>Credential</Th><Th>Checked</Th></tr></thead>
              <tbody>
                {items.map((i) => (
                  <Tr key={i.id}>
                    <Td className="font-medium">{humanize(i.provider)}</Td>
                    <Td><Badge tone={i.status === 'connected' ? 'strong' : i.status === 'drift' ? 'warning' : 'danger'}>{humanize(i.status)}</Badge></Td>
                    <Td className="font-mono text-small text-text-muted">{maskTail(i.credential_prefix)}</Td>
                    <Td className="text-text-muted">{relativeTime(i.last_checked_at)}</Td>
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

export function FlagsmithIntegration() {
  return (
    <>
      <PageHeader title="Flagsmith connection" eyebrow="Integrations" description="Feature state and targeting stay in Flagsmith. ReleaseMind reads and verifies; every write is followed by a read-back." />
      <Card>
        <NotConnected capability="Flagsmith connection" milestone="M3" endpoint="POST /api/v1/integrations/flagsmith">
          Saving a token will verify it with a live read before it is stored. Flagsmith paths are UNVERIFIED until recorded in the verification log.
        </NotConnected>
      </Card>
    </>
  )
}

export function GithubIntegration() {
  return (
    <>
      <PageHeader title="GitHub connection" eyebrow="Integrations" description="Read-only GitHub App: metadata, contents, pull requests, checks and workflow runs." />
      <Card>
        <CardBody>
          <NotConnected capability="GitHub App" milestone="M3" endpoint="POST /webhooks/github">
            Webhook signatures are verified with HMAC-SHA256 in constant time before any payload is parsed.
          </NotConnected>
        </CardBody>
      </Card>
    </>
  )
}
