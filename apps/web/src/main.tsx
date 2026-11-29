import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { BrowserRouter } from 'react-router-dom'
import { ClerkProvider } from '@clerk/react'
import { ui } from '@clerk/ui'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { Toaster } from 'sonner'
import '@/index.css'
import { App } from '@/App'
import { ApiProvider } from '@/lib/api'
import { ApiError } from '@/lib/api'
import { clerkAppearance } from '@/lib/clerk-appearance'
import { ConfigError } from '@/pages/ConfigError'

const key = import.meta.env.VITE_CLERK_PUBLISHABLE_KEY

const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      staleTime: 15_000,
      refetchOnWindowFocus: false,
      retry: (count, err) => !(err instanceof ApiError && err.status >= 400 && err.status < 500) && count < 2,
    },
  },
})

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    {key ? (
      <ClerkProvider publishableKey={key} appearance={clerkAppearance} ui={ui}>
        <QueryClientProvider client={queryClient}>
          <ApiProvider>
            <BrowserRouter>
              <App />
            </BrowserRouter>
            <Toaster theme="dark" position="bottom-right" toastOptions={{ style: { background: 'var(--rm-surface-raised)', border: '1px solid var(--rm-border-strong)', color: 'var(--rm-text)' } }} />
          </ApiProvider>
        </QueryClientProvider>
      </ClerkProvider>
    ) : (
      <ConfigError missing="VITE_CLERK_PUBLISHABLE_KEY" />
    )}
  </StrictMode>,
)
