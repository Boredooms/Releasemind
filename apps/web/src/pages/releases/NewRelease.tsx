import { useNavigate } from 'react-router-dom'
import { zodResolver } from '@hookform/resolvers/zod'
import { useForm } from 'react-hook-form'
import { z } from 'zod'
import { toast } from 'sonner'
import { PageHeader } from '@/components/PageHeader'
import { Button } from '@/components/ui/button'
import { Card, CardBody, CardHeader, CardTitle } from '@/components/ui/card'
import { Field } from '@/components/ui/label'
import { Input, Select } from '@/components/ui/input'
import { LoadingState, EmptyState, ErrorState } from '@/components/states'
import { ApiError } from '@/lib/api'
import { useCreateRelease, useProjects } from '@/lib/queries'
import { Link } from 'react-router-dom'

// Canonical defaults from docs: ladder 1/5/10/25/50/100, thresholds 1.5 / 2.0 / 500 / 100, window 300 s.
const schema = z.object({
  project_id: z.string().min(1, 'Choose a project'),
  name: z.string().trim().min(3, 'At least 3 characters').max(120),
  environment: z.enum(['development', 'staging', 'production']),
  feature_key: z.string().trim().min(1, 'A Flagsmith feature is required to start'),
  segment_key: z.string().trim().optional(),
  ladder: z.string().refine((s) => {
    const n = s.split(',').map((x) => Number(x.trim()))
    return n.length >= 1 && n.length <= 8 && n.every((x, i) => Number.isInteger(x) && x >= 1 && x <= 100 && (i === 0 || x > n[i - 1])) && n.at(-1) === 100
  }, 'Ascending whole percentages, at most 8, ending in 100'),
  window_seconds: z.coerce.number().int().min(60).max(86400),
  max_payment_failure_rate: z.coerce.number().min(0).max(100),
  max_error_rate: z.coerce.number().min(0).max(100),
  max_p95_latency_ms: z.coerce.number().int().min(1).max(600000),
  minimum_sample_count: z.coerce.number().int().min(0).max(1_000_000),
  approval_ttl_seconds: z.coerce.number().int().min(300).max(604800),
})
type In = z.input<typeof schema>
type Out = z.output<typeof schema>

export function NewRelease() {
  const projects = useProjects()
  const create = useCreateRelease()
  const nav = useNavigate()
  const { register, handleSubmit, formState: { errors } } = useForm<In, unknown, Out>({
    resolver: zodResolver(schema),
    defaultValues: {
      project_id: '', name: '', environment: 'production', feature_key: '', segment_key: '', ladder: '1, 5, 10, 25, 50, 100',
      window_seconds: 300, max_payment_failure_rate: 1.5, max_error_rate: 2.0, max_p95_latency_ms: 500, minimum_sample_count: 100, approval_ttl_seconds: 86400,
    },
  })

  const submit = handleSubmit(async (v) => {
    try {
      const r = await create.mutateAsync({
        project_id: v.project_id,
        name: v.name,
        environment: v.environment,
        window_seconds: v.window_seconds,
        flags: [{ feature_key: v.feature_key, segment_key: v.segment_key || null }],
        stages: v.ladder.split(',').map((x) => ({ percentage: Number(x.trim()) })),
        policy: {
          max_payment_failure_rate: v.max_payment_failure_rate,
          max_error_rate: v.max_error_rate,
          max_p95_latency_ms: v.max_p95_latency_ms,
          minimum_sample_count: v.minimum_sample_count,
          approval_ttl_seconds: v.approval_ttl_seconds,
        },
      })
      toast.success('Release created as draft')
      nav(`/app/releases/${r.id}`)
    } catch (e) {
      const msg = e instanceof ApiError ? (e.code === 'release.invalid_stages' ? 'The stage ladder is invalid.' : e.code === 'resource.conflict' ? 'This project already has a release with that name, or a release that is still open. Choose another name or finish the open release first.' : e.message) : 'Could not create the release'
      toast.error(msg)
    }
  })

  if (projects.isPending) return <LoadingState rows={6} />
  if (projects.isError) return <ErrorState error={projects.error} onRetry={() => projects.refetch()} />
  if (projects.data.length === 0)
    return <EmptyState title="Create a project first" action={<Button asChild variant="primary"><Link to="/app/projects">Go to projects</Link></Button>}>Releases belong to a project.</EmptyState>

  return (
    <>
      <PageHeader title="New release" eyebrow="Operate" description="Thresholds are frozen into a snapshot when the release starts and cannot be loosened afterwards." />
      <form onSubmit={submit} className="grid gap-6 lg:grid-cols-2" noValidate>
        <Card>
          <CardHeader><CardTitle>Release</CardTitle></CardHeader>
          <CardBody className="space-y-4">
            <Field label="Project" htmlFor="project" error={errors.project_id?.message}>
              <Select id="project" aria-invalid={!!errors.project_id} {...register('project_id')}>
                <option value="">Select a project</option>
                {projects.data.map((p) => <option key={p.id} value={p.id}>{p.name}</option>)}
              </Select>
            </Field>
            <Field label="Name" htmlFor="name" error={errors.name?.message}>
              <Input id="name" placeholder="Payment Engine V2" aria-invalid={!!errors.name} {...register('name')} />
            </Field>
            <Field label="Environment" htmlFor="env">
              <Select id="env" {...register('environment')}>
                <option value="production">Production</option>
                <option value="staging">Staging</option>
                <option value="development">Development</option>
              </Select>
            </Field>
            <div className="grid grid-cols-2 gap-3">
              <Field label="Flagsmith feature" htmlFor="feature" error={errors.feature_key?.message}>
                <Input id="feature" className="font-mono" placeholder="release_payment_v2" aria-invalid={!!errors.feature_key} {...register('feature_key')} />
              </Field>
              <Field label="Segment" htmlFor="segment" error={errors.segment_key?.message}>
                <Input id="segment" className="font-mono" placeholder="payment_v2_canary" {...register('segment_key')} />
              </Field>
            </div>
            <Field label="Rollout stages (%)" htmlFor="ladder" error={errors.ladder?.message} hint="Max 8 stages, ascending, terminal 100.">
              <Input id="ladder" className="font-mono" aria-invalid={!!errors.ladder} {...register('ladder')} />
            </Field>
          </CardBody>
        </Card>
        <Card>
          <CardHeader><CardTitle>Guardrails</CardTitle></CardHeader>
          <CardBody className="grid grid-cols-2 gap-4">
            <Field label="Max payment failure (%)" htmlFor="pf" error={errors.max_payment_failure_rate?.message}><Input id="pf" type="number" step="0.01" className="tabular" {...register('max_payment_failure_rate')} /></Field>
            <Field label="Max error rate (%)" htmlFor="er" error={errors.max_error_rate?.message}><Input id="er" type="number" step="0.01" className="tabular" {...register('max_error_rate')} /></Field>
            <Field label="Max P95 latency (ms)" htmlFor="p95" error={errors.max_p95_latency_ms?.message}><Input id="p95" type="number" className="tabular" {...register('max_p95_latency_ms')} /></Field>
            <Field label="Minimum samples" htmlFor="ms" error={errors.minimum_sample_count?.message}><Input id="ms" type="number" className="tabular" {...register('minimum_sample_count')} /></Field>
            <Field label="Window (seconds)" htmlFor="win" error={errors.window_seconds?.message}><Input id="win" type="number" className="tabular" {...register('window_seconds')} /></Field>
            <Field label="Approval TTL (seconds)" htmlFor="ttl" error={errors.approval_ttl_seconds?.message}><Input id="ttl" type="number" className="tabular" {...register('approval_ttl_seconds')} /></Field>
            <p className="col-span-2 text-small text-text-faint">Fewer samples than the minimum yields an unknown decision, never a pass.</p>
          </CardBody>
        </Card>
        <div className="flex gap-3 lg:col-span-2">
          <Button type="submit" variant="primary" disabled={create.isPending}>{create.isPending ? 'Creating…' : 'Create draft release'}</Button>
          <Button type="button" variant="ghost" onClick={() => nav('/app/releases')}>Cancel</Button>
        </div>
      </form>
    </>
  )
}
