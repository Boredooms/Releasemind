import { Link } from 'react-router-dom'
import { Activity, AlertOctagon, ArrowRight, FolderGit2, GitPullRequest, ShieldCheck, CircleHelp } from 'lucide-react'
import { PageHeader } from '@/components/PageHeader'
import { MetricTile } from '@/components/MetricTile'
import { QueryBoundary } from '@/components/QueryBoundary'
import { StatusBadge } from '@/components/status'
import { EmptyState, ErrorState } from '@/components/states'
import { Button } from '@/components/ui/button'
import { Card, CardHeader, CardTitle } from '@/components/ui/card'
import { Table, Td, Th, Tr } from '@/components/ui/table'
import { useDashboard, useMe, useReleases } from '@/lib/queries'
import { relativeTime } from '@/lib/format'
import { Onboarding } from '@/pages/Organizations'

export function CommandCenter() {
  const me = useMe()
  const dash = useDashboard()
  const releases = useReleases()

  if (me.isPending) return <PageHeader title="Command Center" description="Loading your workspace." />
  if (me.isError) return <ErrorState error={me.error} onRetry={() => me.refetch()} />
  if (me.data.organizations.length === 0) return <Onboarding />

  const d = dash.data
  return (
    <>
      <PageHeader
        title="Command Center"
        eyebrow="Operate"
        description="What needs a decision right now, and what is exposed to users."
        actions={
          <Button asChild variant="primary">
            <Link to="/app/releases/new">New release</Link>
          </Button>
        }
      />
      {dash.isError ? (
        <Card className="mb-6">
          <ErrorState error={dash.error} onRetry={() => dash.refetch()} />
        </Card>
      ) : (
        <section aria-label="Summary" className="mb-6 grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
          <MetricTile label="Active releases" value={d?.active_releases} loading={dash.isPending} icon={<GitPullRequest className="size-4" />} hint="running, paused or awaiting approval" />
          <MetricTile label="Pending approvals" value={d?.pending_approvals} loading={dash.isPending} icon={<ShieldCheck className="size-4" />} hint="expire after their TTL" />
          <MetricTile label="Open incidents" value={d?.open_incidents} loading={dash.isPending} icon={<AlertOctagon className="size-4" />} />
          <MetricTile label="Unknown decisions, 24h" value={d?.unknown_decisions_24h} loading={dash.isPending} icon={<CircleHelp className="size-4" />} hint="not enough evidence to pass or block" />
        </section>
      )}
      <Card>
        <CardHeader>
          <CardTitle>Recent releases</CardTitle>
          <Button asChild variant="ghost" size="sm">
            <Link to="/app/releases">
              All releases <ArrowRight className="size-3.5" aria-hidden />
            </Link>
          </Button>
        </CardHeader>
        <QueryBoundary
          query={releases}
          rows={4}
          empty={
            <EmptyState
              title="No releases yet"
              action={
                <Button asChild variant="primary">
                  <Link to="/app/releases/new">Create your first release</Link>
                </Button>
              }
            >
              A release links a Flagsmith feature to a staged rollout and the evidence that gates each stage.
            </EmptyState>
          }
        >
          {(items) => (
            <Table>
              <thead>
                <tr>
                  <Th>Release</Th>
                  <Th>Status</Th>
                  <Th>Exposure</Th>
                  <Th>Updated</Th>
                </tr>
              </thead>
              <tbody>
                {items.slice(0, 6).map((r) => (
                  <Tr key={r.id}>
                    <Td>
                      <Link to={`/app/releases/${r.id}`} className="font-medium text-text hover:underline">
                        {r.name}
                      </Link>
                      <p className="text-small text-text-faint">{r.environment}</p>
                    </Td>
                    <Td><StatusBadge status={r.status} /></Td>
                    <Td className="tabular">{r.current_percentage == null ? '—' : `${r.current_percentage}%`}</Td>
                    <Td className="text-text-muted">{relativeTime(r.started_at ?? r.created_at)}</Td>
                  </Tr>
                ))}
              </tbody>
            </Table>
          )}
        </QueryBoundary>
      </Card>
      <p className="mt-6 flex items-center gap-2 text-small text-text-faint">
        <Activity className="size-3.5" aria-hidden /> Exposure shows only verified percentages. A stage that is authorised but not yet verified stays at its previous value.
        <FolderGit2 className="hidden" aria-hidden />
      </p>
    </>
  )
}
