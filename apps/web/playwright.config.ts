import { defineConfig } from '@playwright/test'

// E2E_BASE_URL targets a deployed origin; without it the local dev server is started and used.
const baseURL = process.env.E2E_BASE_URL ?? 'http://localhost:5173'
const local = !process.env.E2E_BASE_URL

export default defineConfig({
  testDir: './e2e',
  timeout: 120_000,
  expect: { timeout: 10_000 },
  use: { baseURL, colorScheme: 'dark' },
  projects: [
    // Needs nothing but the web app: runs in CI on every push.
    { name: 'public', testMatch: ['public.spec.ts', 'shots.spec.ts'] },
    // Needs the Clerk test user, the control plane and the providers (credentials from the repo-root .env).
    { name: 'live', testIgnore: ['public.spec.ts', 'shots.spec.ts'] },
  ],
  webServer: local ? { command: 'bun run dev', url: 'http://localhost:5173', reuseExistingServer: true, timeout: 60_000 } : undefined,
})