import { zodResolver } from '@hookform/resolvers/zod'
import { useForm } from 'react-hook-form'
import { z } from 'zod'
import { toast } from 'sonner'
import { Building2 } from 'lucide-react'
import { PageHeader } from '@/components/PageHeader'
import { Card, CardBody, CardHeader, CardTitle } from '@/components/ui/card'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Field } from '@/components/ui/label'
import { Badge } from '@/components/ui/badge'
import { QueryBoundary } from '@/components/QueryBoundary'
import { ApiError } from '@/lib/api'
import { useCreateOrg, useMe } from '@/lib/queries'
import { useUi } from '@/stores/ui'
import { slugify } from '@/lib/slug'

const schema = z.object({
  name: z.string().trim().min(2, 'At least 2 characters').max(120),
  slug: z.string().regex(/^[a-z0-9][a-z0-9-]{1,38}[a-z0-9]$/, 'Lowercase letters, digits and hyphens, 3 to 40 characters'),
})
type Values = z.infer<typeof schema>

export function CreateOrgForm({ onDone }: { onDone?: () => void }) {
  const create = useCreateOrg()
  const setActive = useUi((s) => s.setActiveOrg)
  const { register, handleSubmit, setValue, formState: { errors } } = useForm<Values>({ resolver: zodResolver(schema), defaultValues: { name: '', slug: '' } })
  const onSubmit = handleSubmit(async (v) => {
    try {
      const r = await create.mutateAsync(v)
      setActive(r.organization_id)
      toast.success('Organisation created')
      onDone?.()
    } catch (e) {
      toast.error(e instanceof ApiError ? e.message : 'Could not create the organisation')
    }
  })
  return (
    <form onSubmit={onSubmit} className="space-y-4" noValidate>
      <Field label="Organisation name" htmlFor="org-name" error={errors.name?.message}>
        <Input id="org-name" placeholder="PayFlow" aria-invalid={!!errors.name} {...register('name', { onChange: (e) => setValue('slug', slugify(e.target.value), { shouldValidate: false }) })} />
      </Field>
      <Field label="URL slug" htmlFor="org-slug" error={errors.slug?.message} hint="Immutable after creation.">
        <Input id="org-slug" className="font-mono" placeholder="payflow" aria-invalid={!!errors.slug} {...register('slug')} />
      </Field>
      <Button type="submit" variant="primary" disabled={create.isPending}>
        {create.isPending ? 'Creating…' : 'Create organisation'}
      </Button>
    </form>
  )
}

export function Onboarding() {
  return (
    <div className="mx-auto mt-12 max-w-md">
      <Card>
        <CardHeader>
          <CardTitle>Create your organisation</CardTitle>
          <Building2 className="size-4 text-text-faint" aria-hidden />
        </CardHeader>
        <CardBody>
          <p className="mb-4 text-body text-text-muted">An organisation is the tenant boundary. You become its owner. Data from other organisations is never visible to you.</p>
          <CreateOrgForm />
        </CardBody>
      </Card>
    </div>
  )
}

export function Organizations() {
  const me = useMe()
  const active = useUi((s) => s.activeOrgId)
  const setActive = useUi((s) => s.setActiveOrg)
  return (
    <>
      <PageHeader title="Organisations" eyebrow="Admin" description="Organisations you belong to. Switching changes every query and header sent to the API." />
      <div className="grid gap-6 lg:grid-cols-[1fr_380px]">
        <Card>
          <QueryBoundary query={me} isEmpty={(d) => d.organizations.length === 0} rows={3}>
            {(d) => (
              <ul className="divide-y divide-border">
                {d.organizations.map((o) => (
                  <li key={o.id} className="flex items-center justify-between gap-3 px-4 py-3">
                    <div className="min-w-0">
                      <p className="truncate font-medium text-text">{o.name}</p>
                      <p className="font-mono text-small text-text-faint">{o.slug}</p>
                    </div>
                    <div className="flex items-center gap-3">
                      <Badge>{o.role.replace('_', ' ')}</Badge>
                      {o.id === active ? <Badge tone="strong">Active</Badge> : <Button size="sm" onClick={() => setActive(o.id)}>Switch</Button>}
                    </div>
                  </li>
                ))}
              </ul>
            )}
          </QueryBoundary>
        </Card>
        <Card>
          <CardHeader><CardTitle>New organisation</CardTitle></CardHeader>
          <CardBody><CreateOrgForm /></CardBody>
        </Card>
      </div>
    </>
  )
}
