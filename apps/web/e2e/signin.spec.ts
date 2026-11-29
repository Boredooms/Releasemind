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
  console.log(JSON.stringify(calls, null, 1))
  await page.screenshot({ path: 'test-results/signed-in-shell.png', fullPage: true })
})
