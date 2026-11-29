import { useEffect, type ReactNode } from 'react'
import { Link, NavLink } from 'react-router-dom'
import { useAuth } from '@clerk/react'
import { motion, useReducedMotion, useScroll, useTransform } from 'motion/react'
import Lenis from 'lenis'
import gsap from 'gsap'
import { ScrollTrigger } from 'gsap/ScrollTrigger'
import { GithubMark } from './GithubMark'
import SmoothButton from '@/components/smoothui/smooth-button'
import ScrollProgress from '@/components/smoothui/scroll-progress'
import { Logo } from './Logo'
import { cn } from '@/lib/utils'

gsap.registerPlugin(ScrollTrigger)

export const REPO_URL = 'https://github.com/Boredooms/Releasemind'

/** Lenis smooth scroll driven by GSAP's ticker so ScrollTrigger stays in sync. Off for reduced motion. */
function useSmoothScroll() {
  const reduce = useReducedMotion()
  useEffect(() => {
    if (reduce) return
    const lenis = new Lenis({ duration: 1.05, easing: (t) => 1 - Math.pow(1 - t, 4), smoothWheel: true })
    lenis.on('scroll', ScrollTrigger.update)
    const tick = (time: number) => lenis.raf(time * 1000)
    gsap.ticker.add(tick)
    gsap.ticker.lagSmoothing(0)
    return () => {
      gsap.ticker.remove(tick)
      lenis.destroy()
    }
  }, [reduce])
}

function Header() {
  const { isSignedIn } = useAuth()
  const { scrollY } = useScroll()
  // The bar materialises as content passes under it: border and backdrop arrive together.
  const border = useTransform(scrollY, [0, 80], ['oklch(1 0 0 / 0)', 'oklch(1 0 0 / 0.1)'])
  const bg = useTransform(scrollY, [0, 80], ['oklch(0 0 0 / 0)', 'oklch(0 0 0 / 0.72)'])
  const link = ({ isActive }: { isActive: boolean }) =>
    cn('rounded-md px-3 py-1.5 text-sm transition-colors duration-150', isActive ? 'text-foreground' : 'text-muted-foreground hover:text-foreground')
  return (
    <motion.header style={{ borderColor: border, backgroundColor: bg }} className="fixed inset-x-0 top-0 z-50 border-b backdrop-blur-xl backdrop-saturate-150">
      <div className="mx-auto flex h-16 max-w-6xl items-center justify-between px-5">
        <Link to="/" className="flex items-center gap-2.5" aria-label="ReleaseMind home">
          <Logo />
          <span className="text-[15px] font-semibold tracking-[-0.01em]">ReleaseMind</span>
        </Link>
        <nav aria-label="Main" className="hidden items-center gap-1 md:flex">
          <NavLink to="/features" className={link}>Features</NavLink>
          <a href={`${REPO_URL}/tree/main/docs`} className={link({ isActive: false })} target="_blank" rel="noreferrer">Docs</a>
          <a href={REPO_URL} className={cn(link({ isActive: false }), 'inline-flex items-center gap-1.5')} target="_blank" rel="noreferrer">
            <GithubMark /> GitHub
          </a>
        </nav>
        <div className="flex items-center gap-2">
          {isSignedIn ? (
            <SmoothButton asChild variant="solid" size="sm" shape="pill"><Link to="/app">Open dashboard</Link></SmoothButton>
          ) : (
            <>
              <SmoothButton asChild variant="ghost" size="sm" shape="pill"><Link to="/login">Sign in</Link></SmoothButton>
              <SmoothButton asChild variant="solid" size="sm" shape="pill"><Link to="/register">Start a release</Link></SmoothButton>
            </>
          )}
        </div>
      </div>
    </motion.header>
  )
}

function Footer() {
  const cols: [string, [string, string][]][] = [
    ['Product', [['Features', '/features'], ['Sign in', '/login'], ['Create account', '/register']]],
    ['Project', [['Repository', REPO_URL], ['Architecture decisions', `${REPO_URL}/tree/main/docs/adr`], ['Specification', `${REPO_URL}/tree/main/docs`]]],
  ]
  return (
    <footer className="border-t border-border">
      <div className="mx-auto grid max-w-6xl gap-10 px-5 py-14 md:grid-cols-[1.4fr_1fr_1fr]">
        <div className="max-w-xs">
          <div className="flex items-center gap-2.5"><Logo /><span className="font-semibold">ReleaseMind</span></div>
          <p className="mt-3 text-sm text-muted-foreground">Progressive delivery that only moves on evidence. Flagsmith keeps the flags; ReleaseMind decides when they may change.</p>
        </div>
        {cols.map(([title, items]) => (
          <div key={title}>
            <p className="text-sm font-medium">{title}</p>
            <ul className="mt-3 space-y-2">
              {items.map(([label, to]) => (
                <li key={label}>
                  {to.startsWith('http') ? (
                    <a href={to} target="_blank" rel="noreferrer" className="text-sm text-muted-foreground transition-colors hover:text-foreground">{label}</a>
                  ) : (
                    <Link to={to} className="text-sm text-muted-foreground transition-colors hover:text-foreground">{label}</Link>
                  )}
                </li>
              ))}
            </ul>
          </div>
        ))}
      </div>
      <div className="mx-auto max-w-6xl px-5 pb-10 text-xs text-[var(--faint-foreground)]">Built on PostgreSQL, Flagsmith, GitHub, Clerk, Resend and Better Stack.</div>
    </footer>
  )
}

export function MarketingLayout({ children }: { children: ReactNode }) {
  useSmoothScroll()
  return (
    <div className="min-h-screen bg-background text-foreground">
      <ScrollProgress variant="bar" position="top" thickness={2} color="var(--foreground)" className="!fixed !top-0 z-[60]" />
      <Header />
      <main>{children}</main>
      <Footer />
    </div>
  )
}
