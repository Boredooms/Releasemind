import { expect, test } from '@playwright/test'
import { apiGet, ensureOrg, signIn } from './helpers'

// Step-2 screens against the live backend, signed in as the test user. Real data or an honest state only.
test('step-2 screens with live data', async ({ page }) => {
  test.setTimeout(8 * 60_000)
  await page.setViewportSize({ width: 1440, height: 900 })
  await signIn(page)
  await ensureOrg(page)
  const rel = (await apiGet<{ items: { id: string }[] }>(page, '/releases')).items[0]?.id
  const inc = (await apiGet<{ items: { id: string; release_id: string | null }[] }>(page, '/incidents')).items[0]
  const shot = (n: string) => page.screenshot({ path: `test-results/step2/${n}.png`, fullPage: true })

  await page.goto('/app/approvals?status=all')
  await expect(page.getByRole('table').or(page.getByText(/No .* approvals|Nothing awaiting/)).first()).toBeVisible({ timeout: 30_000 })
  await shot('approvals')

  await page.goto('/app/incidents')
  await expect(page.getByRole('table').or(page.getByText('No incidents')).first()).toBeVisible({ timeout: 30_000 })
  await shot('incidents')
  if (inc?.release_id) {
    await page.goto(`/app/autopsy/${inc.release_id}`)
    await expect(page.getByText('What tripped')).toBeVisible({ timeout: 30_000 })
    await page.waitForLoadState('networkidle').catch(() => {})
    await shot('autopsy')
  }

  await page.goto('/app/system')
  await expect(page.getByTestId('overall')).toBeVisible({ timeout: 30_000 })
  await shot('system-status')

  await page.goto('/app/settings')
  await expect(page.getByLabel('Business failure event')).toHaveValue(/.+/, { timeout: 45_000 })
  await expect(page.getByTestId('gh-installed')).toBeVisible({ timeout: 45_000 })
  await shot('settings')

  await page.goto('/app/integrations/github')
  await expect(page.getByRole('combobox', { name: 'Repository' })).toBeVisible({ timeout: 60_000 })
  await shot('github')

  if (rel) {
    await page.goto(`/app/releases/${rel}?tab=ai`)
    await page.getByRole('button', { name: 'Summarise this release' }).click()
    await expect(page.getByText('AI-generated · advisory only').or(page.getByText(/NVIDIA|ai\./)).first()).toBeVisible({ timeout: 120_000 })
    await page.waitForTimeout(1500)
    await shot('ai-summary')
  }
})