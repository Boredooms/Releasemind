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