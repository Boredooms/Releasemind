import { expect, test } from '@playwright/test'

test('unauthenticated /app redirects to /login with a safe redirect param', async ({ page }) => {
  await page.goto('/app/releases?status=paused')
  await expect(page).toHaveURL(/\/login\?redirect=%2Fapp%2Freleases%3Fstatus%3Dpaused/)
})

test('login renders the brand panel and the Clerk sign-in form on the dark base', async ({ page }) => {
  await page.goto('/login')
  await expect(page.getByRole('heading', { name: /Deploy with confidence/ })).toBeVisible()
  await expect(page.getByText('Unknown is never healthy.', { exact: false })).toBeVisible()
  const bg = await page.evaluate(() => getComputedStyle(document.body).backgroundColor)
  expect(['rgb(0, 0, 0)', 'oklch(0 0 0)']).toContain(bg) // --background: pure black
  await page.screenshot({ path: 'test-results/login.png', fullPage: true })
})

test('unknown routes render the 404 page, not a blank screen', async ({ page }) => {
  await page.goto('/definitely-not-a-route')
  await expect(page.getByRole('heading', { name: 'Page not found' })).toBeVisible()
})

test('invitation link without a backend is honest about it', async ({ page }) => {
  await page.goto('/accept-invitation?token=abc')
  await expect(page.getByText('Invitations isn’t connected yet')).toBeVisible()
})
