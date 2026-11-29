import { expect, test } from '@playwright/test'
import { signIn } from './helpers'

test('test user signs in through Clerk and the browser reaches a protected control-plane endpoint', async ({ page }) => {
  const calls: { url: string; status: number }[] = []
  page.on('response', (r) => {
    if (r.url().includes('/api/v1/')) calls.push({ url: r.url(), status: r.status() })
  })
  page.on('requestfailed', (r) => calls.push({ url: `${r.url()} (${r.failure()?.errorText})`, status: 0 }))
  await signIn(page)
  await expect(page.getByRole('navigation').first()).toBeVisible()
  await expect.poll(() => calls.find((c) => c.url.endsWith('/api/v1/me'))?.status, { timeout: 20_000 }).toBe(200)
  // A user with no organisation must not trigger org-scoped calls (they would be 403).
  await page.waitForTimeout(1500)
  const api = calls.filter((c) => c.url.includes('/api/v1/'))
  expect(api.map((c) => c.url.replace(/^.*\/api\/v1/, ''))).toEqual(['/me'])
  expect(api.every((c) => c.status === 200)).toBe(true)
  await page.screenshot({ path: 'test-results/signed-in-shell.png', fullPage: true })
})
