import { expect, test } from '@playwright/test'
import { ensureOrg, ensureProject, signIn } from './helpers'

// Real: NVIDIA proposes the edit, a person reviews the diff, the GitHub App opens the pull request.
test('AI change: propose → review diff → open a real pull request on the project repository', async ({ page }) => {
  test.setTimeout(6 * 60_000)
  await page.setViewportSize({ width: 1440, height: 900 })
  await signIn(page)
  await ensureOrg(page)
  await ensureProject(page)
  await page.goto('/app/integrations/github')
  await expect(page.getByRole('option', { name: 'README.md' })).toBeAttached({ timeout: 90_000 })
  await page.getByLabel('File').selectOption('README.md')
  await page.getByLabel('What should change').fill('Add a short "Releases" section explaining that changes ship through ReleaseMind: 1, 5, 10, 25, 50 and 100 percent stages, each gated by a passing telemetry window and a person approving.')
  await page.screenshot({ path: 'test-results/ai/1-instruction.png', fullPage: true })
  await page.getByRole('button', { name: /Propose change/ }).click()
  await expect(page.getByTestId('diff')).toBeVisible({ timeout: 180_000 })
  await expect(page.getByTestId('diff').locator('[data-kind="add"]').first()).toBeVisible()
  await page.getByTestId('diff').scrollIntoViewIfNeeded()
  await page.screenshot({ path: 'test-results/ai/2-diff.png', fullPage: true })
  await page.getByRole('button', { name: /Open pull request/ }).click()
  const link = page.getByRole('link', { name: /Open on GitHub/ })
  await expect(link).toBeVisible({ timeout: 60_000 })
  const href = (await link.getAttribute('href')) ?? ''
  expect(href).toMatch(/^https:\/\/github\.com\/Boredooms\/test-demo\/pull\/\d+$/)
  console.log('pull request', href)
  await page.screenshot({ path: 'test-results/ai/3-opened.png', fullPage: true })
  await page.reload()
  await expect(page.getByRole('link', { name: /Add a short "Releases" section|Releases/ }).first()).toBeVisible({ timeout: 90_000 })
  await page.screenshot({ path: 'test-results/ai/4-pull-list.png', fullPage: true })
})