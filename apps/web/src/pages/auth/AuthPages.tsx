import type { ReactNode } from 'react'
import { SignIn, SignUp } from '@clerk/react'
import { useSearchParams } from 'react-router-dom'
import { ShieldCheck, Activity, Undo2 } from 'lucide-react'
import { NotConnected } from '@/components/states'

function AuthFrame({ children }: { children: ReactNode }) {
  return (
    <div className="grid min-h-screen bg-bg-base text-text lg:grid-cols-[1fr_minmax(420px,520px)]">
      <section className="hidden flex-col justify-between border-r border-border bg-bg-subtle p-12 lg:flex">
        <div className="flex items-center gap-2">
          <div className="grid size-8 place-items-center rounded-md bg-text font-mono text-small font-bold text-bg-base">RM</div>
          <span className="text-h2">ReleaseMind</span>
        </div>
        <div>
          <h1 className="max-w-md text-display text-text">Deploy with confidence. Release with evidence.</h1>
          <ul className="mt-8 space-y-4 text-body text-text-muted">
            <li className="flex gap-3"><ShieldCheck className="mt-0.5 size-4 shrink-0 text-text" aria-hidden />Every stage advance needs a fresh pass decision and a verified provider read.</li>
            <li className="flex gap-3"><Activity className="mt-0.5 size-4 shrink-0 text-text" aria-hidden />Missing telemetry is unknown. It is never treated as healthy.</li>
            <li className="flex gap-3"><Undo2 className="mt-0.5 size-4 shrink-0 text-text" aria-hidden />Pausing never changes exposure. Rollback has its own approval path.</li>
          </ul>
        </div>
        <p className="text-small text-text-faint">Release intelligence and progressive delivery.</p>
      </section>
      <main className="grid place-items-center p-6">{children}</main>
    </div>
  )
}

export function Login() {
  const [params] = useSearchParams()
  const redirect = params.get('redirect')
  const safe = redirect && redirect.startsWith('/app') ? redirect : '/app'
  return (
    <AuthFrame>
      <SignIn routing="path" path="/login" signUpUrl="/register" forceRedirectUrl={safe} />
    </AuthFrame>
  )
}

export function Register() {
  return (
    <AuthFrame>
      <SignUp routing="path" path="/register" signInUrl="/login" forceRedirectUrl="/app" />
    </AuthFrame>
  )
}

/** Password reset is part of Clerk's sign-in flow; this route opens it. */
export function ForgotPassword() {
  return (
    <AuthFrame>
      <SignIn routing="path" path="/forgot-password" signUpUrl="/register" forceRedirectUrl="/app" />
    </AuthFrame>
  )
}

export function AcceptInvitation() {
  const [params] = useSearchParams()
  return (
    <AuthFrame>
      <div className="max-w-sm rounded-lg border border-border bg-surface">
        <NotConnected capability="Invitations" milestone="M2" endpoint="POST /api/v1/invitations/{token}/accept">
          {params.get('token') ? 'Your invitation link was received, but accepting invitations is not available yet.' : 'No invitation token in this link.'}
        </NotConnected>
      </div>
    </AuthFrame>
  )
}
