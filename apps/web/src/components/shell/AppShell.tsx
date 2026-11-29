import { useEffect, useMemo, useState } from 'react'
import { Link, NavLink, Outlet, useLocation, useNavigate } from 'react-router-dom'
import { UserButton } from '@clerk/react'
import { Check, ChevronsUpDown, PanelLeftClose, PanelLeftOpen, Plus, Search } from 'lucide-react'
import * as DM from '@radix-ui/react-dropdown-menu'
import { AnimatePresence, motion, useReducedMotion } from 'motion/react'
import { useQueryClient } from '@tanstack/react-query'
import { CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList } from '@/components/smoothui/command'
import Kbd from '@/components/smoothui/kbd'
import CountBadge from '@/components/smoothui/count-badge'
import { NAV } from '@/lib/nav'
import { cn } from '@/lib/utils'
import { useApprovals, useMe } from '@/lib/queries'
import { springSnappy } from '@/lib/motion'
import { useUi } from '@/stores/ui'
import { TooltipProvider } from '@/components/ui/tooltip'
import { Skeleton } from '@/components/ui/skeleton'
import { Logo } from '@/pages/marketing/Logo'
import { Onboarding } from '@/pages/Organizations'
import { Breadcrumbs } from './Breadcrumbs'

/** Routes that work before the user belongs to an organisation. Everything else needs one. */
const ORG_FREE = ['/app/organizations', '/app/settings/profile']

function OrgSwitcher({ collapsed }: { collapsed: boolean }) {
  const me = useMe()
  const { activeOrgId, setActiveOrg } = useUi()
  const qc = useQueryClient()
  const orgs = me.data?.organizations ?? []
  const active = orgs.find((o) => o.id === activeOrgId)
  if (me.isPending) return <Skeleton className="h-9 w-full" />
  if (orgs.length === 0) return null
  return (
    <DM.Root>
      <DM.Trigger
        aria-label="Switch organisation"
        className="flex h-9 w-full items-center gap-2 rounded-lg px-2 text-left outline-none transition-[background-color,transform] duration-150 hover:bg-[var(--surface)] focus-visible:ring-2 focus-visible:ring-ring active:scale-[0.98]"
      >
        <span className="grid size-6 shrink-0 place-items-center rounded-md bg-foreground text-[11px] font-semibold text-background">{active?.name.slice(0, 1).toUpperCase() ?? '?'}</span>
        {!collapsed && (
          <>
            <span className="min-w-0 flex-1">
              <span className="block truncate text-body font-medium text-foreground">{active?.name ?? 'Select organisation'}</span>
              <span className="block truncate text-micro text-text-faint">{active?.role.replace('_', ' ')}</span>
            </span>
            <ChevronsUpDown className="size-3.5 text-text-faint" aria-hidden />
          </>
        )}
      </DM.Trigger>
      <DM.Portal>
        <DM.Content
          align="start"
          sideOffset={6}
          style={{ transformOrigin: 'var(--radix-dropdown-menu-content-transform-origin)' }}
          className="z-60 min-w-60 rounded-xl border border-border-strong bg-[var(--popover)] p-1 shadow-[0_16px_40px_-12px_oklch(0_0_0/0.7)] data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=open]:zoom-in-[0.97] data-[state=open]:duration-150"
        >
          {orgs.map((o) => (
            <DM.Item
              key={o.id}
              onSelect={() => {
                setActiveOrg(o.id)
                qc.invalidateQueries()
              }}
              className="flex cursor-pointer items-center justify-between gap-6 rounded-lg px-2 py-1.5 text-body text-foreground outline-hidden data-highlighted:bg-[var(--surface-raised)]"
            >
              <span className="truncate">{o.name}</span>
              {o.id === activeOrgId ? <Check className="size-3.5" aria-hidden /> : <span className="text-small text-text-faint">{o.role.replace('_', ' ')}</span>}
            </DM.Item>
          ))}
          <DM.Separator className="my-1 h-px bg-border" />
          <DM.Item asChild className="flex cursor-pointer items-center gap-2 rounded-lg px-2 py-1.5 text-body text-muted-foreground outline-hidden data-highlighted:bg-[var(--surface-raised)] data-highlighted:text-foreground">
            <Link to="/app/organizations"><Plus className="size-3.5" aria-hidden /> New organisation</Link>
          </DM.Item>
        </DM.Content>
      </DM.Portal>
    </DM.Root>
  )
}

/** ⌘K / Ctrl K. Opens instantly: it is used too often to animate. */
function CommandPalette({ open, setOpen, perms }: { open: boolean; setOpen: (o: boolean) => void; perms: Set<string> }) {
  const nav = useNavigate()
  return (
    <CommandDialog open={open} onOpenChange={setOpen} title="Go to" description="Jump to any screen">
      <CommandInput placeholder="Go to a screen…" />
      <CommandList>
        <CommandEmpty>No screen matches.</CommandEmpty>
        {NAV.map((g) => (
          <CommandGroup key={g.label} heading={g.label}>
            {g.items.filter((i) => !i.permission || perms.has(i.permission)).map((i) => (
              <CommandItem key={i.to} value={`${g.label} ${i.label}`} onSelect={() => { setOpen(false); nav(i.to) }}>
                <i.icon className="size-4 text-muted-foreground" aria-hidden /> {i.label}
              </CommandItem>
            ))}
          </CommandGroup>
        ))}
        <CommandGroup heading="Actions">
          <CommandItem value="new release" onSelect={() => { setOpen(false); nav('/app/releases/new') }}><Plus className="size-4 text-muted-foreground" aria-hidden /> New release</CommandItem>
        </CommandGroup>
      </CommandList>
    </CommandDialog>
  )
}

export function AppShell() {
  const me = useMe()
  const { activeOrgId, setActiveOrg, sidebarCollapsed, toggleSidebar } = useUi()
  const reduce = useReducedMotion()
  const loc = useLocation()
  const [palette, setPalette] = useState(false)
  const pendingApprovals = (useApprovals().data ?? []).filter((a) => a.status === 'pending').length
  const orgs = useMemo(() => me.data?.organizations ?? [], [me.data])
  useEffect(() => {
    if (!me.data) return
    if (orgs.length === 0) return setActiveOrg(null)
    if (!activeOrgId || !orgs.some((o) => o.id === activeOrgId)) setActiveOrg(me.data.active_organization_id ?? orgs[0].id)
  }, [me.data, orgs, activeOrgId, setActiveOrg])
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault()
        setPalette((o) => !o)
      }
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [])
  const active = orgs.find((o) => o.id === activeOrgId)
  const perms = new Set(active?.permissions ?? [])
  const gated = me.data && orgs.length === 0 && !ORG_FREE.some((p) => loc.pathname === p)

  return (
    <TooltipProvider>
      <div className="flex min-h-screen bg-background">
        <a href="#main" className="sr-only focus:not-sr-only focus:absolute focus:left-2 focus:top-2 focus:z-80 focus:rounded-md focus:bg-[var(--surface-raised)] focus:px-3 focus:py-2">Skip to content</a>
        <aside
          aria-label="Primary"
          className={cn('sticky top-0 z-20 hidden h-screen shrink-0 flex-col border-r border-border bg-[var(--background-subtle)] transition-[width] duration-200 ease-out md:flex', sidebarCollapsed ? 'w-[60px]' : 'w-64')}
        >
          <div className="flex h-14 items-center gap-2.5 px-4">
            <Link to="/" aria-label="ReleaseMind home" className="text-foreground"><Logo /></Link>
            {!sidebarCollapsed && <span className="text-[15px] font-semibold tracking-[-0.01em]">ReleaseMind</span>}
          </div>
          <div className="px-2 pb-2"><OrgSwitcher collapsed={sidebarCollapsed} /></div>
          <div className="px-2 pb-3">
            <button
              type="button"
              onClick={() => setPalette(true)}
              className="flex h-8 w-full items-center gap-2 rounded-lg border border-border bg-background px-2.5 text-small text-text-faint transition-[border-color,color] duration-150 hover:border-border-strong hover:text-muted-foreground"
              aria-label="Search screens"
            >
              <Search className="size-3.5" aria-hidden />
              {!sidebarCollapsed && <><span className="flex-1 text-left">Search</span><Kbd>Ctrl K</Kbd></>}
            </button>
          </div>
          <nav className="flex-1 space-y-5 overflow-y-auto px-2 pb-4">
            {NAV.map((g) => {
              const items = g.items.filter((i) => !i.permission || perms.has(i.permission) || !me.data)
              if (items.length === 0) return null
              return (
                <div key={g.label}>
                  {!sidebarCollapsed && <p className="px-2.5 pb-1.5 text-micro text-text-faint">{g.label}</p>}
                  <ul className="space-y-px">
                    {items.map((i) => (
                      <li key={i.to}>
                        <NavLink
                          to={i.to}
                          end={i.end}
                          title={sidebarCollapsed ? i.label : undefined}
                          className={({ isActive }) =>
                            cn('relative flex h-8 items-center gap-2.5 rounded-lg px-2.5 text-body outline-none transition-colors duration-150 focus-visible:ring-2 focus-visible:ring-ring', isActive ? 'text-foreground' : 'text-muted-foreground hover:text-foreground')
                          }
                        >
                          {({ isActive }) => (
                            <>
                              {isActive && (
                                <motion.span
                                  layoutId={reduce ? undefined : 'nav-active'}
                                  transition={springSnappy}
                                  className="absolute inset-0 rounded-lg bg-[var(--surface-raised)] shadow-[inset_0_1px_0_oklch(1_0_0/0.06)]"
                                />
                              )}
                              <i.icon className="relative size-4 shrink-0" aria-hidden />
                              {!sidebarCollapsed && <span className="relative truncate">{i.label}</span>}
                              {i.to === '/app/approvals' && pendingApprovals > 0 && !sidebarCollapsed && <span className="relative ml-auto" aria-label={` pending`}><CountBadge count={pendingApprovals} max={99} variant="count" /></span>}
                            </>
                          )}
                        </NavLink>
                      </li>
                    ))}
                  </ul>
                </div>
              )
            })}
          </nav>
          <div className="border-t border-border p-2">
            <button
              type="button"
              onClick={toggleSidebar}
              aria-label={sidebarCollapsed ? 'Expand sidebar' : 'Collapse sidebar'}
              className="flex h-8 w-full items-center gap-2.5 rounded-lg px-2.5 text-body text-muted-foreground transition-[color,background-color,transform] duration-150 hover:bg-[var(--surface)] hover:text-foreground active:scale-[0.98]"
            >
              {sidebarCollapsed ? <PanelLeftOpen className="size-4" /> : <PanelLeftClose className="size-4" />}
              {!sidebarCollapsed && 'Collapse'}
            </button>
          </div>
        </aside>

        <div className="flex min-w-0 flex-1 flex-col">
          <header className="sticky top-0 z-10 flex h-14 items-center justify-between gap-4 border-b border-border bg-background/75 px-5 backdrop-blur-xl backdrop-saturate-150 md:px-8">
            <div className="flex min-w-0 items-center gap-3">
              <Link to="/app" className="text-foreground md:hidden" aria-label="Command Center"><Logo /></Link>
              <Breadcrumbs path={loc.pathname} />
            </div>
            <div className="flex items-center gap-2">
              <button type="button" onClick={() => setPalette(true)} className="grid size-8 place-items-center rounded-lg text-muted-foreground hover:bg-[var(--surface)] hover:text-foreground md:hidden" aria-label="Search screens">
                <Search className="size-4" />
              </button>
              <UserButton />
            </div>
          </header>
          <main id="main" className="mx-auto w-full max-w-[1240px] flex-1 px-5 py-8 md:px-8">
            <AnimatePresence mode="wait" initial={false}>
              <motion.div
                key={gated ? 'onboarding' : loc.pathname}
                initial={reduce ? false : { opacity: 0, y: 4 }}
                animate={{ opacity: 1, y: 0 }}
                exit={reduce ? undefined : { opacity: 0, transition: { duration: 0.08 } }}
                transition={{ duration: 0.18, ease: [0.23, 1, 0.32, 1] }}
              >
                {gated ? <Onboarding /> : <Outlet />}
              </motion.div>
            </AnimatePresence>
          </main>
        </div>
      </div>
      <CommandPalette open={palette} setOpen={setPalette} perms={perms} />
    </TooltipProvider>
  )
}
