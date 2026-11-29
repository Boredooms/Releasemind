import { test } from '@playwright/test'
import { apiGet, ensureOrg, signIn } from './helpers'

// Visual review of every signed-in screen against the live backend (real data or honest states).
test('screenshot every app screen', async ({ page }) => {
  test.setTimeout(15 * 60_000)
  await page.setViewportSize({ width: 1440, height: 900 })
  await signIn(page)
  await ensureOrg(page)
  const rel = (await apiGet<{ items: { id: string }[] }>(page, '/releases')).items[0]?.id ?? 'none'
  const appr = (await apiGet<{ items: { id: string }[] }>(page, '/approvals')).items[0]?.id ?? 'none'
  const inc = (await apiGet<{ items: { id: string }[] }>(page, '/incidents')).items[0]?.id ?? 'none'
  const proj = (await apiGet<{ items: { id: string }[] }>(page, '/projects')).items[0]?.id ?? 'none'
  const routes: [string, string][] = [
    ['command-center', '/app'], ['releases', '/app/releases'], ['release-new', '/app/releases/new'], ['release-detail', `/app/releases/${rel}`],
    ['release-timeline', `/app/releases/${rel}/timeline`], ['approvals', '/app/approvals?status=all'], ['approval-detail', `/app/approvals/${appr}`],
    ['observatory', '/app/observatory'], ['observatory-detail', `/app/observatory/${rel}`], ['decisions', '/app/decisions'],
    ['flagsmith', '/app/flagsmith'], ['flagsmith-features', '/app/flagsmith/features'], ['flagsmith-segments', '/app/flagsmith/segments'],
    ['experiments', '/app/experiments'], ['projects', '/app/projects'], ['project-detail', `/app/projects/${proj}`],
    ['incidents', '/app/incidents'], ['incident-detail', `/app/incidents/${inc}`], ['autopsy', `/app/autopsy/${rel}`], ['memory', '/app/memory'],
    ['audit', '/app/audit'], ['integrations', '/app/integrations'], ['integrations-flagsmith', '/app/integrations/flagsmith'],
    ['integrations-github', '/app/integrations/github'], ['team', '/app/team'], ['roles', '/app/team/roles'], ['api-keys', '/app/settings/api-keys'],
    ['organizations', '/app/organizations'], ['system', '/app/system'], ['settings', '/app/settings'], ['profile', '/app/settings/profile'],
  ]
  for (const [name, path] of routes) {
    await page.goto(path)
    await page.waitForLoadState('networkidle', { timeout: 30_000 }).catch(() => {})
    await page.waitForTimeout(900)
    await page.screenshot({ path: `test-results/app/${name}.png`, fullPage: true })
  }
})