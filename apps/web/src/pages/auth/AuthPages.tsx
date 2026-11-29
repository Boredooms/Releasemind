import type { ReactNode } from 'react'
import { SignIn, SignUp } from '@clerk/react'
import { Link, useSearchParams } from 'react-router-dom'
import { motion, useReducedMotion } from 'motion/react'
import { NotConnected } from '@/components/states'
import { Logo } from '@/pages/marketing/Logo'
import { STAGES } from '@/pages/marketing/RolloutLadder'
import { easeOut } from '@/lib/motion'

/** The ladder, drawn quietly: the same picture the product makes, without the numbers shouting. */
function LadderArt() {
  const reduce = useReducedMotion()
  return (
    <div aria-hidden className="flex h-48 items-end gap-3">
      {STAGES.map((s, i) => (
        <motion.div
          key={s}
          className="w-10 rounded-t-md border border-border bg-[var(--surface)]"
          style={{ height: `${18 + i * 15}%`, transformOrigin: 'bottom' }}
          initial={reduce ? false : { scaleY: 0.4, opacity: 0 }}
          animate={{ scaleY: 1, opacity: i < 3 ? 1 : 0.45 }}
          transition={{ duration: 0.8, delay: 0.1 + i * 0.07, ease: easeOut }}
        >
          <span className="block pt-2 text-center font-mono text-[11px] text-muted-foreground">{s}%</span>
        </motion.div>
      ))}
    </div>
  )
}

function AuthFrame({ children, title, line }: { children: ReactNode; title: string; line: string }) {
  return (
    <div className="grid min-h-screen bg-background text-foreground lg:grid-cols-[1.05fr_minmax(440px,0.95fr)]">
      <section className="relative hidden overflow-hidden border-r border-border lg:flex lg:flex-col lg:justify-between lg:p-12">
        <div aria-hidden className="pointer-events-none absolute -left-40 -top-40 size-[32rem] rounded-full bg-[radial-gradient(closest-side,oklch(1_0_0/0.07),transparent)]" />
        <Link to="/" className="relative flex items-center gap-2.5"><Logo /><span className="text-[15px] font-semibold">ReleaseMind</span></Link>
        <div className="relative">
          <LadderArt />
          <h1 className="mt-10 max-w-md text-[2.5rem] font-semibold leading-[1.05] tracking-[-0.035em]">{title}</h1>
          <p className="mt-4 max-w-sm text-muted-foreground">{line}</p>
        </div>
        <p className="relative text-sm text-[var(--faint-foreground)]">Unknown is never healthy. Thresholds freeze at start. Every write is read back.</p>
      </section>
      <main className="flex flex-col items-center justify-center p-6">
        <Link to="/" className="mb-8 flex items-center gap-2.5 lg:hidden"><Logo /><span className="font-semibold">ReleaseMind</span></Link>
        <div className="w-full max-w-[400px]">{children}</div>
      </main>
    </div>
  )
}

export function Login() {
  const [params] = useSearchParams()
  const redirect = params.get('redirect')
  const safe = redirect && redirect.startsWith('/app') ? redirect : '/app'
  return (
    <AuthFrame title="Deploy with confidence. Release with evidence." line="Sign in to see which releases are waiting on you, and why.">
      <SignIn routing="path" path="/login" signUpUrl="/register" forceRedirectUrl={safe} />
    </AuthFrame>
  )
}
export function Register() {
  return (
    <AuthFrame title="Your first release starts at one percent." line="Create an account, connect Flagsmith, and map one flag. Nothing changes in production until you start.">
      <SignUp routing="path" path="/register" signInUrl="/login" forceRedirectUrl="/app" />
    </AuthFrame>
  )
}
/** Password reset is part of Clerk's sign-in flow; this route opens it. */
export function ForgotPassword() {
  return (
    <AuthFrame title="Back in, in a minute." line="We send a code to the email on your account.">
      <SignIn routing="path" path="/forgot-password" signUpUrl="/register" forceRedirectUrl="/app" />
    </AuthFrame>
  )
}
export function AcceptInvitation() {
  const [params] = useSearchParams()
  return (
    <AuthFrame title="You have been invited." line="Invitations join you to an organisation with a role chosen by its owner.">
      <div className="rounded-2xl border border-border bg-[var(--background-subtle)]">
        <NotConnected capability="Invitations" milestone="M2" endpoint="POST /api/v1/invitations/{token}/accept">
          {params.get('token') ? 'Your invitation link was received, but accepting invitations is not available yet.' : 'No invitation token in this link.'}
        </NotConnected>
      </div>
    </AuthFrame>
  )
}
