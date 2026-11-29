import { test } from '@playwright/test'
for (const [name, path] of [['landing', '/'], ['features', '/features'], ['login', '/login'], ['register', '/register']] as const) {
  test(`marketing ${name}`, async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 900 })
    await page.goto(path)
    await page.waitForTimeout(2500)
    await page.screenshot({ path: `test-results/m-${name}.png`, fullPage: name !== 'landing' })
  })
}