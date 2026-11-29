import { defineConfig } from '@playwright/test'

export default defineConfig({
  testDir: './e2e',
  use: { baseURL: 'http://localhost:5173', colorScheme: 'dark' },
  webServer: { command: 'bun run dev', url: 'http://localhost:5173', reuseExistingServer: true, timeout: 60_000 },
})