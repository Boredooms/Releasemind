import { readFileSync } from 'node:fs'
import path from 'node:path'
import type { Page } from '@playwright/test'

/** Reads only the named keys from the repository-root .env (gitignored). Never logs values. */
export function rootEnv(...keys: string[]): Record<string, string> {
  const text = readFileSync(path.resolve(import.meta.dirname, '../../../.env'), 'utf8')
  const out: Record<string, string> = {}
  for (const line of text.split(/\r?\n/)) {
    const m = /^([A-Z0-9_]+)=(.*)$/.exec(line)
    if (m && keys.includes(m[1])) out[m[1]] = m[2].replace(/^"(.*)"$/, '$1')
  }
  for (const k of keys) if (!out[k]) throw new Error(`${k} is missing from .env`)
  return out
}

/** Signs in through the real Clerk form with the test user. */
export async function signIn(page: Page) {
  const { TEST_USER_EMAIL, TEST_USER_PASSWORD } = rootEnv('TEST_USER_EMAIL', 'TEST_USER_PASSWORD')
  await page.goto('/login')
  await page.getByLabel(/email address/i).fill(TEST_USER_EMAIL)
  await page.getByRole('button', { name: 'Continue', exact: true }).click()
  await page.locator('input[name=password]:not([disabled])').fill(TEST_USER_PASSWORD)
  await page.getByRole('button', { name: 'Continue', exact: true }).click()
  await page.waitForURL(/\/app/, { timeout: 30_000 })
}

/** Creates the organisation through the real onboarding form if the test user has none yet. */
export async function ensureOrg(page: Page, name = 'PayFlow', slug = 'payflow-demo') {
  const create = page.getByRole('button', { name: 'Create organisation' })
  if (await create.waitFor({ timeout: 10_000 }).then(() => true, () => false)) {
    await page.getByLabel('Organisation name').fill(name)
    await page.getByLabel('URL slug').fill(slug)
    await create.click()
    await page.getByText('Create your organisation').waitFor({ state: 'detached', timeout: 20_000 })
  }
}

/** Creates the canonical project through the real dialog if it is not listed. */
export async function ensureProject(page: Page, name = 'proj_payflow', slug = 'proj-payflow', repo = 'Boredooms/test-demo') {
  await page.goto('/app/projects')
  const row = page.getByRole('link', { name })
  // Wait for the list to settle (table or empty state) before deciding.
  await page.getByRole('table').or(page.getByText('No projects yet')).first().waitFor({ timeout: 30_000 })
  if (await row.count()) return
  await page.getByRole('button', { name: /new project/i }).first().click()
  await page.getByLabel('Name', { exact: true }).fill(name)
  await page.getByLabel('Slug').fill(slug)
  await page.getByLabel(/Repository/).fill(repo)
  await page.getByRole('button', { name: 'Create project' }).click()
  await row.waitFor({ timeout: 20_000 })
}
/** Calls the control plane as the signed-in browser user (Clerk session token + active org). Read-only use in tests. */
export async function apiGet<T = unknown>(page: Page, path: string): Promise<T> {
  await page.waitForFunction(() => !!(window as unknown as { Clerk?: { session?: unknown } }).Clerk?.session && !!JSON.parse(localStorage.getItem('rm-ui') ?? '{}')?.state?.activeOrgId, null, { timeout: 30_000 })
  return page.evaluate(async ({ p, base }) => {
    const w = window as unknown as { Clerk: { session: { getToken: () => Promise<string> } } }
    const token = await w.Clerk.session.getToken()
    const org = JSON.parse(localStorage.getItem('rm-ui') ?? '{}')?.state?.activeOrgId
    const r = await fetch(`${base}/api/v1${p}`, { headers: { Authorization: `Bearer ${token}`, 'X-Organization-Id': org } })
    if (!r.ok) throw new Error(`${p} -> ${r.status}`)
    return r.json()
  }, { p: path, base: API_BASE }) as Promise<T>
}

/** Calls the control plane with a body as the signed-in browser user. */
export async function apiSend<T = unknown>(page: Page, method: 'POST' | 'DELETE', path: string, body?: unknown): Promise<T> {
  await apiGet(page, '/me')
  return page.evaluate(async ({ p, base, method, body }) => {
    const w = window as unknown as { Clerk: { session: { getToken: () => Promise<string> } } }
    const token = await w.Clerk.session.getToken()
    const org = JSON.parse(localStorage.getItem('rm-ui') ?? '{}')?.state?.activeOrgId
    const r = await fetch(`${base}/api/v1${p}`, {
      method,
      headers: { Authorization: `Bearer ${token}`, 'X-Organization-Id': org, 'Content-Type': 'application/json' },
      body: body === undefined ? undefined : JSON.stringify(body),
    })
    if (!r.ok) throw new Error(`${method} ${p} -> ${r.status}`)
    return r.json()
  }, { p: path, base: API_BASE, method, body }) as Promise<T>
}

/** Control-plane origin for direct API reads: E2E_API_BASE_URL for a deployed run, else the local service. */
export const API_BASE = (process.env.E2E_API_BASE_URL ?? 'http://localhost:8080').replace(/\/$/, '')

/** Reads the segment split straight from Flagsmith, independent of ReleaseMind, to confirm the read-back. */
export async function flagsmithSplit(projectId = 57058, segmentName = 'payment_v2_canary'): Promise<number | null> {
  const { FLAGSMITH_ORGANIZATION_TOKEN } = rootEnv('FLAGSMITH_ORGANIZATION_TOKEN')
  const h = { Authorization: `Api-Key ${FLAGSMITH_ORGANIZATION_TOKEN}`, Accept: 'application/json' }
  const list = await (await fetch(`https://api.flagsmith.com/api/v1/projects/${projectId}/segments/?q=${segmentName}`, { headers: h })).json()
  const seg = (list.results ?? []).find((s: { name: string }) => s.name === segmentName)
  if (!seg) return null
  const find = (rules: { conditions?: { operator: string; value: string }[]; rules?: unknown[] }[]): number | null => {
    for (const r of rules ?? []) {
      for (const c of r.conditions ?? []) if (c.operator === 'PERCENTAGE_SPLIT') return Number(c.value)
      const inner = find((r.rules ?? []) as never)
      if (inner != null) return inner
    }
    return null
  }
  return find(seg.rules)
}