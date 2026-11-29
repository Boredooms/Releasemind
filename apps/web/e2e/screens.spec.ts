import { expect, test } from '@playwright/test'
import { ensureOrg, ensureProject, signIn } from './helpers'

test.describe.configure({ mode: 'serial' })

test('API keys: create shows the secret once, list shows the prefix, revoke is audited', async ({ page }) => {
  await signIn(page)
  await ensureOrg(page)
  await ensureProject(page)
  await page.goto('/app/settings/api-keys')
  // Revoke active keys left behind by earlier interrupted runs, so the screen stays tidy.
  await page.getByRole('table').or(page.getByText('No API keys')).first().waitFor({ timeout: 30_000 })
  for (;;) {
    const stale = page.getByRole('row', { name: /^e2e-/ }).filter({ has: page.getByRole('button', { name: 'Revoke' }) }).first()
    if (!(await stale.count())) break
    await stale.getByRole('button', { name: 'Revoke' }).click()
    await page.getByRole('dialog').getByRole('button', { name: 'Revoke key' }).click()
    await expect(page.getByRole('dialog')).toHaveCount(0)
    await expect(stale).not.toContainText('active', { timeout: 15_000 }).catch(() => {})
    await page.waitForTimeout(800)
  }
  const name = `e2e-${Date.now()}`
  await page.getByRole('button', { name: /new key/i }).click()
  await page.getByLabel('Name').fill(name)
  await page.getByRole('button', { name: 'Create key' }).click()
  const secret = (await page.getByTestId('secret').textContent()) ?? ''
  expect(secret.length).toBeGreaterThan(20)
  // The real secret never lands in an artefact.
  await page.screenshot({ path: 'test-results/api-keys-created.png', fullPage: true, mask: [page.getByTestId('secret')] })
  await page.getByRole('button', { name: /i have stored it/i }).click()
  await expect(page.getByTestId('secret')).toHaveCount(0)
  const row = page.getByRole('row', { name: new RegExp(name) })
  const prefix = ((await row.locator('p.font-mono').textContent()) ?? '').replace('…', '')
  expect(prefix.length).toBeGreaterThan(4)
  expect(secret).toContain(prefix)
  await expect(row).not.toContainText(secret)
  await row.getByRole('button', { name: 'Revoke' }).click()
  await page.getByRole('dialog').getByRole('button', { name: 'Revoke key' }).click()
  await expect(row).toContainText('revoked')
  await expect(row).toContainText('You (Test User)')
  await page.screenshot({ path: 'test-results/api-keys-revoked.png', fullPage: true })
})