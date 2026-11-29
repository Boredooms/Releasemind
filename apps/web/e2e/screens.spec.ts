import { expect, test } from '@playwright/test'
import { ensureOrg, ensureProject, rootEnv, signIn } from './helpers'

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
test('Flagsmith: connect from the UI with live verification, test, provision with read-back, map', async ({ page }) => {
  const { FLAGSMITH_ORGANIZATION_TOKEN } = rootEnv('FLAGSMITH_ORGANIZATION_TOKEN')
  await signIn(page)
  await ensureOrg(page)
  await ensureProject(page)
  await page.goto('/app/integrations/flagsmith')
  const connectBtn = page.getByRole('button', { name: 'Verify and connect' })
  const status = page.getByTestId('fs-status')
  await connectBtn.or(status).first().waitFor({ timeout: 30_000 })
  if (await connectBtn.count()) {
    // A wrong key is refused by Flagsmith itself and nothing is stored.
    await page.getByLabel('Organisation API key').fill('definitely-not-a-valid-flagsmith-key')
    await page.getByLabel('Flagsmith project id (optional)').fill('57058')
    await connectBtn.click()
    await expect(page.locator('[data-sonner-toast]').first()).toBeVisible({ timeout: 30_000 })
    await expect(connectBtn).toBeVisible()
    await page.getByLabel('Organisation API key').fill(FLAGSMITH_ORGANIZATION_TOKEN)
    await connectBtn.click()
  }
  await expect(status).toContainText('Connected', { timeout: 45_000 })
  await page.getByRole('button', { name: /test connection/i }).click()
  await expect(page.getByText(/Live read OK/)).toBeVisible({ timeout: 45_000 })
  await page.getByRole('button', { name: 'Provision and verify' }).click()
  await expect(page.getByText(/Verified in Development/)).toBeVisible({ timeout: 60_000 })
  await expect(page.getByLabel('Business failure event')).toHaveValue('payment.failed')
  await page.getByRole('button', { name: 'Save mapping' }).click()
  await expect(page.getByText('Mapping saved')).toBeVisible({ timeout: 20_000 })
  await expect(page.getByRole('cell', { name: 'release_payment_v2' })).toBeVisible({ timeout: 30_000 })
  await expect(page.getByRole('cell', { name: 'payment_v2_canary' })).toBeVisible()
  await page.screenshot({ path: 'test-results/flagsmith-connected.png', fullPage: true })
})

test('GitHub: status shows the app installed on the project repository and lists real pull requests', async ({ page }) => {
  await signIn(page)
  await ensureOrg(page)
  await ensureProject(page)
  await page.goto('/app/integrations/github')
  await expect(page.getByTestId('gh-installed')).toContainText('installed', { timeout: 45_000 })
  await expect(page.getByText('Boredooms/test-demo').first()).toBeVisible()
  await expect(page.getByRole('link', { name: /#\d+ / }).first().or(page.getByText('No pull requests'))).toBeVisible({ timeout: 60_000 })
  await page.screenshot({ path: 'test-results/github-status.png', fullPage: true })
})