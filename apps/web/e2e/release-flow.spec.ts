import { expect, test, type Page } from '@playwright/test'
import { apiGet, apiSend, ensureOrg, ensureProject, flagsmithSplit, rootEnv, signIn } from './helpers'

// The whole release flow through the UI, against the real control plane, orchestrator, telemetry engine,
// hosted Supabase and the real Flagsmith project. Windows use the canonical 300 s, so this takes ~13 minutes.
test.describe.configure({ mode: 'serial', timeout: 25 * 60_000 })

interface Stage { id: string; position: number; percentage: number; status: string; window_closes_at: string | null }
interface Rel { id: string; status: string; current_percentage: number | null; current_stage_id: string | null; window_seconds: number; stages: Stage[] }

async function release(page: Page, id: string) {
  return apiGet<Rel>(page, `/releases/${id}`)
}
async function waitFor<T>(what: string, fn: () => Promise<T>, ok: (v: T) => boolean, timeoutMs: number, everyMs = 5_000): Promise<T> {
  const end = Date.now() + timeoutMs
  let last: T | undefined
  while (Date.now() < end) {
    last = await fn()
    if (ok(last)) return last
    await new Promise((r) => setTimeout(r, everyMs))
  }
  throw new Error(`timed out waiting for ${what}; last: ${JSON.stringify(last)?.slice(0, 400)}`)
}
/** Synthetic events are stamped 60–179 s in the past, so send them once the active window is ≥185 s old. */
async function waitUntilWindowAge(page: Page, id: string, ageSeconds: number) {
  const r = await release(page, id)
  const st = r.stages.find((s) => s.id === r.current_stage_id)
  if (!st?.window_closes_at) throw new Error('active stage has no window')
  const started = Date.parse(st.window_closes_at) - r.window_seconds * 1000
  const wait = started + ageSeconds * 1000 - Date.now()
  if (wait > 0) await page.waitForTimeout(wait)
}
async function click(page: Page, name: string | RegExp) {
  await page.getByRole('button', { name }).first().click()
}

// A deployed run (E2E_TELEMETRY_URL set) cannot use the synthetic generator: production refuses it. It sends the same
// canonical windows (1 000 samples; healthy 0.8 % failures, P95 280 ms; regression 2.4 %, P95 620 ms) through the
// public ingest API with a project API key, exactly as an SDK client would.
const TELEMETRY = process.env.E2E_TELEMETRY_URL?.replace(/\/$/, '')
function windowEvents(releaseId: string, profile: 'healthy' | 'regression') {
  const failures = profile === 'healthy' ? 8 : 24
  const p95 = profile === 'healthy' ? 280 : 620
  const every = 1000 / failures
  const now = Date.now()
  return Array.from({ length: 1000 }, (_, i) => {
    const failed = i % every === 0 && i / every < failures
    return {
      event_id: crypto.randomUUID(),
      event_type: failed ? 'payment.failed' : 'payment.completed',
      release_id: releaseId,
      identity_id: `e2e_user_${i % 400}`,
      variant: 'treatment',
      latency_ms: i < 950 ? p95 - (i % 40) : p95 + 20 + (i % 200),
      success: !failed,
      occurred_at: new Date(now - (60 + (i % 120)) * 1000).toISOString(),
      source: 'application',
      attributes: { currency: 'USD' },
    }
  })
}
async function sendWindow(page: Page, releaseId: string, profile: 'healthy' | 'regression', apiKey: string | null) {
  if (!TELEMETRY || !apiKey) {
    await click(page, profile === 'healthy' ? 'Send healthy window' : 'Send regression window')
    await expect(page.getByText(/Sent 1000 synthetic events/)).toBeVisible({ timeout: 30_000 })
    return
  }
  const events = windowEvents(releaseId, profile)
  let accepted = 0
  for (let i = 0; i < events.length; i += 500) {
    const r = await fetch(`${TELEMETRY}/api/v1/telemetry/batches`, {
      method: 'POST',
      headers: { Authorization: `Bearer ${apiKey}`, 'Content-Type': 'application/json' },
      body: JSON.stringify({ events: events.slice(i, i + 500) }),
    })
    const body = await r.json()
    if (!r.ok) throw new Error(`ingest -> ${r.status} ${JSON.stringify(body).slice(0, 300)}`)
    accepted += body.accepted ?? 0
    if (body.accepted !== 500) console.log('ingest', JSON.stringify(body).slice(0, 400))
  }
  expect(accepted).toBe(1000)
}
test('release flow: create → analyse → start (1 %, read back) → pass → approve → 5 % (read back) → regression blocks → incident → rollback (read back)', async ({ page }) => {
  await signIn(page)
  await ensureOrg(page)
  await ensureProject(page)

  // A single-owner organisation must allow self-approval to approve its own advances (approval-workflow.md).
  await page.goto('/app/settings')
  const self = page.getByTestId('self-approval')
  await expect(self).toBeVisible({ timeout: 30_000 })
  if ((await self.textContent()) === 'Off') {
    await page.getByRole('switch', { name: 'Allow self-approval' }).click()
    await expect(self).toHaveText('On')
  }

  // Approval emails also go to this address (Organisation settings → Approval email recipients).
  const recipients = page.getByLabel('Approval email recipients')
  await recipients.fill('cdevargho@gmail.com')
  const save = page.getByRole('button', { name: 'Save recipients' })
  if (await save.isEnabled()) {
    await save.click()
    await expect(page.getByText('Recipients saved')).toBeVisible({ timeout: 20_000 })
  }

  // Flagsmith connected and mapped (connect through the UI if this project is not connected yet).
  await page.goto('/app/integrations/flagsmith')
  const connect = page.getByRole('button', { name: 'Verify and connect' })
  await connect.or(page.getByTestId('fs-status')).first().waitFor({ timeout: 30_000 })
  if (await connect.count()) {
    await page.getByLabel('Organisation API key').fill(rootEnv('FLAGSMITH_ORGANIZATION_TOKEN').FLAGSMITH_ORGANIZATION_TOKEN)
    await page.getByLabel('Flagsmith project id (optional)').fill('57058')
    await connect.click()
    await expect(page.getByTestId('fs-status')).toContainText('Connected', { timeout: 45_000 })
  }
  await page.getByLabel('Business failure event').fill('payment.failed')
  await click(page, 'Save mapping')
  await expect(page.getByText('Mapping saved')).toBeVisible({ timeout: 20_000 })

  // One open release per project: roll back anything left over from an interrupted run.
  const projects = await apiGet<{ items: { id: string; name: string }[] }>(page, '/projects')
  const projectId = projects.items.find((p) => p.name === 'proj_payflow')!.id
  if (TELEMETRY) {
    // Revoke keys left by an interrupted deployed run before issuing this run's key.
    const keys = await apiGet<{ items: { id: string; name: string; revoked_at: string | null }[] }>(page, `/projects/${projectId}/api-keys`)
    for (const k of keys.items.filter((k) => k.name.startsWith('e2e release flow') && !k.revoked_at)) await apiSend(page, 'DELETE', `/projects/${projectId}/api-keys/${k.id}`)
  }
  const key = TELEMETRY
    ? await apiSend<{ secret: string; key: { id: string } }>(page, 'POST', `/projects/${projectId}/api-keys`, { name: `e2e release flow ${Date.now()}` })
    : null
  const open = (await apiGet<{ items: { id: string; project_id: string; status: string }[] }>(page, '/releases')).items.filter(
    (r) => r.project_id === projectId && !['completed', 'rolled_back', 'cancelled', 'failed'].includes(r.status),
  )
  for (const r of open) {
    await page.goto(`/app/releases/${r.id}`)
    const cancel = page.getByRole('button', { name: 'Cancel', exact: true })
    const rollback = page.getByRole('button', { name: 'Roll back' })
    await cancel.or(rollback).first().waitFor({ timeout: 20_000 })
    if (await rollback.count()) {
      await rollback.click()
      await page.getByLabel(/Reason/).fill('Clean up an interrupted end-to-end run')
      await page.getByRole('dialog').getByRole('button', { name: 'Roll back' }).click()
    } else {
      await cancel.click()
    }
    await waitFor('leftover release to end', () => release(page, r.id), (x) => ['rolled_back', 'cancelled', 'failed'].includes(x.status), 120_000)
  }

  // Create the release with canonical values.
  await page.goto('/app/releases/new')
  await page.getByLabel('Project').selectOption({ label: 'proj_payflow' })
  // Release names are unique per project; each run gets its own suffix.
  await page.getByLabel('Name').fill(`Payment Engine V2 · run ${new Date().toISOString().slice(5, 16).replace('T', ' ')}`)
  await page.getByLabel('Flagsmith feature').fill('release_payment_v2')
  await page.getByLabel('Segment').fill('payment_v2_canary')
  await click(page, 'Create draft release')
  await page.waitForURL(/\/app\/releases\/[0-9a-f-]{36}$/, { timeout: 30_000 })
  const id = page.url().split('/').pop()!
  console.log('release', id)

  // Analyse (no linked change yet → degraded, risk stays unknown), then start.
  await click(page, 'Analyze')
  await waitFor('ready', () => release(page, id), (r) => r.status === 'ready', 90_000)
  await page.reload()
  await click(page, 'Start rollout')
  const r1 = await waitFor('stage 1 verified', () => release(page, id), (r) => r.status === 'running' && r.current_percentage === 1, 120_000)
  expect(await flagsmithSplit()).toBe(1)
  await page.reload()
  await expect(page.getByText('Verified 1%')).toBeVisible()
  await page.screenshot({ path: 'test-results/flow-1-running-1pct.png', fullPage: true })

  // Healthy window → pass → approval requested.
  await page.goto(`/app/observatory/${id}`)
  await waitUntilWindowAge(page, id, 185)
  await sendWindow(page, id, 'healthy', key?.secret ?? null)
  await waitFor('approval request', () => apiGet<{ items: { release_id: string; status: string; id: string }[] }>(page, '/approvals'), (a) => a.items.some((x) => x.release_id === id && x.status === 'pending'), 240_000, 10_000)
  await page.reload()
  await expect(page.getByRole('table').getByText('Pass').first()).toBeVisible({ timeout: 30_000 })
  await page.screenshot({ path: 'test-results/flow-2-healthy-window.png', fullPage: true })

  await page.goto('/app/approvals')
  const row = page.getByRole('row', { name: /Payment Engine V2/ }).first()
  await expect(row.getByTestId('ttl')).toHaveText(/^2[34]:\d\d:\d\d$/)
  await page.screenshot({ path: 'test-results/flow-3-approval-pending.png', fullPage: true })
  // The approval email: sent through Resend, then delivered according to Resend's own record.
  await row.getByRole('link', { name: /Payment Engine V2/ }).click()
  const mail = page.getByRole('row', { name: /c•••@gmail\.com/ })
  await expect(mail).toContainText('sent', { timeout: 90_000 })
  await expect(mail.getByTestId('delivery')).toHaveText('delivered', { timeout: 120_000 })
  await page.screenshot({ path: 'test-results/flow-3b-approval-email-delivered.png', fullPage: true })
  await page.goto('/app/approvals')
  await row.getByRole('button', { name: 'Approve' }).click()
  await page.getByRole('dialog').getByRole('button', { name: 'Approve' }).click()
  await waitFor('stage 2 verified', () => release(page, id), (r) => r.current_percentage === 5 && r.status === 'running', 180_000)
  expect(await flagsmithSplit()).toBe(5)

  // Regression window at 5 % → block → paused + incident.
  await page.goto(`/app/observatory/${id}`)
  await waitUntilWindowAge(page, id, 185)
  await sendWindow(page, id, 'regression', key?.secret ?? null)
  await waitFor('block pauses the release', () => release(page, id), (r) => r.status === 'paused', 240_000, 10_000)
  await page.reload()
  await expect(page.getByTestId('health')).toHaveText('critical', { timeout: 30_000 })
  await page.screenshot({ path: 'test-results/flow-4-regression-blocked.png', fullPage: true })
  await page.goto('/app/incidents')
  await expect(page.getByRole('row', { name: /guardrail|Guardrail|block/i }).first()).toBeVisible({ timeout: 30_000 })
  await page.screenshot({ path: 'test-results/flow-5-incident.png', fullPage: true })

  // Roll back to the previous verified stage (1 %), read back.
  await page.goto(`/app/releases/${id}`)
  await click(page, 'Roll back')
  await page.getByLabel(/Reason/).fill('Payment failure 2.4 % over the 1.5 % limit at 5 % exposure')
  await page.getByRole('dialog').getByRole('button', { name: 'Roll back' }).click()
  const done = await waitFor('rolled back', () => release(page, id), (r) => r.status === 'rolled_back', 120_000)
  expect(done.current_percentage).toBe(1)
  expect(await flagsmithSplit()).toBe(1)
  await page.goto(`/app/autopsy/${id}`)
  await expect(page.getByText('What tripped')).toBeVisible({ timeout: 30_000 })
  await expect(page.getByText(/Block/).first()).toBeVisible({ timeout: 30_000 })
  await page.screenshot({ path: 'test-results/flow-6-autopsy.png', fullPage: true })
  await page.goto('/app/system')
  await expect(page.getByTestId('overall')).toBeVisible({ timeout: 30_000 })
  await page.screenshot({ path: 'test-results/flow-7-system-status.png', fullPage: true })
  console.log('stage 1 window', r1.stages[0].window_closes_at)
  if (key) await apiSend(page, 'DELETE', `/projects/${projectId}/api-keys/${key.key.id}`)
})
