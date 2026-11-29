import { useState } from 'react'
import { Link, useParams } from 'react-router-dom'
import { zodResolver } from '@hookform/resolvers/zod'
import { useForm } from 'react-hook-form'
import { z } from 'zod'
import { toast } from 'sonner'
import { Plus } from 'lucide-react'
import { PageHeader } from '@/components/PageHeader'
import { QueryBoundary } from '@/components/QueryBoundary'
import { EmptyState } from '@/components/states'
import { StatusBadge } from '@/components/status'
import { Button } from '@/components/ui/button'
import { Card, CardBody, CardHeader, CardTitle } from '@/components/ui/card'
import { Dialog, DialogContent, DialogTrigger } from '@/components/ui/dialog'
import { Field } from '@/components/ui/label'
import { Input } from '@/components/ui/input'
import { Table, Td, Th, Tr } from '@/components/ui/table'
import { ApiError } from '@/lib/api'
import { absoluteTime } from '@/lib/format'
import { useCreateProject, useMe, useProjects, useReleases } from '@/lib/queries'
import { slugify } from '@/lib/slug'
import { useUi } from '@/stores/ui'

const schema = z.object({
  name: z.string().trim().min(2, 'At least 2 characters').max(80),
  slug: z.string().regex(/^[a-z0-9][a-z0-9-]{1,38}[a-z0-9]$/, 'Lowercase letters, digits and hyphens, 3 to 40 characters'),
  repository_full_name: z.string().trim().regex(/^([\w.-]+\/[\w.-]+)?$/, 'Use owner/repo').optional(),
})
type Values = z.infer<typeof schema>

function CreateProjectDialog() {
  const [open, setOpen] = useState(false)
  const create = useCreateProject()
  const { register, handleSubmit, reset, setValue, formState: { errors } } = useForm<Values>({ resolver: zodResolver(schema) })
  const submit = handleSubmit(async (v) => {
    try {
      await create.mutateAsync({ ...v, repository_full_name: v.repository_full_name || undefined })
      toast.success('Project created')
      reset()
      setOpen(false)
    } catch (e) {
      toast.error(e instanceof ApiError ? (e.code === 'resource.conflict' ? 'That slug is already used in this organisation' : e.message) : 'Could not create the project')
    }
  })
  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogTrigger asChild>
        <Button variant="primary"><Plus className="size-4" aria-hidden /> New project</Button>
      </DialogTrigger>
      <DialogContent title="New project" description="A project groups releases, integrations and policy defaults.">
        <form onSubmit={submit} className="space-y-4" noValidate>
          <Field label="Name" htmlFor="p-name" error={errors.name?.message}>
            <Input id="p-name" aria-invalid={!!errors.name} {...register('name', { onChange: (e) => setValue('slug', slugify(e.target.value)) })} />
          </Field>
          <Field label="Slug" htmlFor="p-slug" error={errors.slug?.message}>
            <Input id="p-slug" className="font-mono" aria-invalid={!!errors.slug} {...register('slug')} />
          </Field>
          <Field label="Repository (optional)" htmlFor="p-repo" error={errors.repository_full_name?.message} hint="owner/repo, used to route GitHub webhooks.">
            <Input id="p-repo" className="font-mono" placeholder="payflow/payments" {...register('repository_full_name')} />
          </Field>
          <Button type="submit" variant="primary" disabled={create.isPending}>{create.isPending ? 'Creating…' : 'Create project'}</Button>
        </form>
      </DialogContent>
    </Dialog>
  )
}

export function Projects() {
  const q = useProjects()
  const me = useMe()
  const org = useUi((s) => s.activeOrgId)
  const canCreate = me.data?.organizations.find((o) => o.id === org)?.permissions.includes('project:create')
  return (
    <>
      <PageHeader title="Projects" eyebrow="Control" description="Each project owns its releases, integrations and API keys. One release per project can be in flight at a time." actions={canCreate ? <CreateProjectDialog /> : undefined} />
      <Card>
        <QueryBoundary
          query={q}
          empty={<EmptyState title="No projects yet" action={canCreate ? <CreateProjectDialog /> : undefined}>Create a project to start planning releases.</EmptyState>}
        >
          {(items) => (
            <Table>
              <thead><tr><Th>Project</Th><Th>Repository</Th><Th>Environment</Th><Th>Created</Th></tr></thead>
              <tbody>
                {items.map((p) => (
                  <Tr key={p.id}>
                    <Td><Link className="font-medium text-text hover:underline" to={`/app/projects/${p.id}`}>{p.name}</Link><p className="font-mono text-small text-text-faint">{p.slug}</p></Td>
                    <Td className="font-mono text-text-muted">{p.repository_full_name ?? '—'}</Td>
                    <Td className="text-text-muted">{p.default_environment}</Td>
                    <Td className="text-text-muted">{absoluteTime(p.created_at)}</Td>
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

export function ProjectOverview() {
  const { projectId = '' } = useParams()
  const projects = useProjects()
  const releases = useReleases()
  const project = projects.data?.find((p) => p.id === projectId)
  return (
    <>
      <PageHeader title={project?.name ?? 'Project'} eyebrow="Project" description={project?.repository_full_name ?? undefined} />
      <QueryBoundary query={projects} isEmpty={(d) => !d.some((p) => p.id === projectId)} empty={<EmptyState title="Project not found">It may belong to another organisation.</EmptyState>}>
        {() => (
          <Card>
            <CardHeader><CardTitle>Releases</CardTitle></CardHeader>
            <CardBody className="p-0">
              <QueryBoundary query={releases} isEmpty={(d) => d.filter((r) => r.project_id === projectId).length === 0} empty={<EmptyState title="No releases in this project" />} rows={3}>
                {(items) => (
                  <Table>
                    <thead><tr><Th>Release</Th><Th>Status</Th><Th>Exposure</Th></tr></thead>
                    <tbody>
                      {items.filter((r) => r.project_id === projectId).map((r) => (
                        <Tr key={r.id}>
                          <Td><Link className="font-medium hover:underline" to={`/app/releases/${r.id}`}>{r.name}</Link></Td>
                          <Td><StatusBadge status={r.status} /></Td>
                          <Td className="tabular">{r.current_percentage == null ? '—' : `${r.current_percentage}%`}</Td>
                        </Tr>
                      ))}
                    </tbody>
                  </Table>
                )}
              </QueryBoundary>
            </CardBody>
          </Card>
        )}
      </QueryBoundary>
    </>
  )
}
