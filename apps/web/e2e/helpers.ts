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
