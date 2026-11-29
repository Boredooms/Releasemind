import { useEffect, useMemo } from 'react'
import { NavLink, Outlet, useLocation } from 'react-router-dom'
import { UserButton } from '@clerk/react'
import { ChevronsUpDown, PanelLeftClose, PanelLeftOpen } from 'lucide-react'
import * as DM from '@radix-ui/react-dropdown-menu'
import { motion, useReducedMotion } from 'framer-motion'
import { NAV } from '@/lib/nav'
import { cn } from '@/lib/utils'
import { useMe } from '@/lib/queries'
import { useUi } from '@/stores/ui'
import { Button } from '@/components/ui/button'
import { TooltipProvider } from '@/components/ui/tooltip'
import { Skeleton } from '@/components/ui/skeleton'
import { Onboarding } from '@/pages/Organizations'
import { Breadcrumbs } from './Breadcrumbs'
import { useQueryClient } from '@tanstack/react-query'

/** Routes that work before the user belongs to an organisation. Everything else needs one. */
const ORG_FREE = ['/app/organizations', '/app/settings/profile']
export function AppShell() {
  const me = useMe()
  const { activeOrgId, setActiveOrg, sidebarCollapsed, toggleSidebar } = useUi()
  const qc = useQueryClient()
  const reduce = useReducedMotion()
  const loc = useLocation()

  const orgs = useMemo(() => me.data?.organizations ?? [], [me.data])
  useEffect(() => {
    if (!me.data) return
    if (orgs.length === 0) return setActiveOrg(null)
    if (!activeOrgId || !orgs.some((o) => o.id === activeOrgId)) setActiveOrg(me.data.active_organization_id ?? orgs[0].id)
  }, [me.data, orgs, activeOrgId, setActiveOrg])

  const active = orgs.find((o) => o.id === activeOrgId)
  const perms = new Set(active?.permissions ?? [])

  return (
    <TooltipProvider>
      <div className="flex min-h-screen bg-bg-base">
        <a href="#main" className="sr-only focus:not-sr-only focus:absolute focus:left-2 focus:top-2 focus:z-[80] focus:rounded-md focus:bg-surface-raised focus:px-3 focus:py-2">
          Skip to content
        </a>
        <aside
          aria-label="Primary"
          className={cn('sticky top-0 z-20 hidden h-screen shrink-0 flex-col border-r border-border bg-bg-subtle transition-[width] duration-slow ease-out md:flex', sidebarCollapsed ? 'w-14' : 'w-60')}
        >
          <div className="flex h-12 items-center gap-2 border-b border-border px-3">
            <div className="grid size-7 place-items-center rounded-md bg-text font-mono text-small font-bold text-bg-base">RM</div>
            {!sidebarCollapsed && <span className="text-h3 text-text">ReleaseMind</span>}
          </div>
          <nav className="flex-1 space-y-4 overflow-y-auto p-2">
            {NAV.map((g) => {
              const items = g.items.filter((i) => !i.permission || perms.has(i.permission) || !me.data)
              if (items.length === 0) return null
              return (
                <div key={g.label}>
                  {!sidebarCollapsed && <p className="label-micro px-2 pb-1">{g.label}</p>}
                  <ul className="space-y-0.5">
                    {items.map((i) => (
                      <li key={i.to}>
                        <NavLink
                          to={i.to}
                          end={i.end}
                          title={sidebarCollapsed ? i.label : undefined}
                          className={({ isActive }) =>
                            cn(
                              'group relative flex h-8 items-center gap-2.5 rounded-md px-2 text-body transition-colors duration-fast ease-out',
                              isActive ? 'bg-surface-raised text-text' : 'text-text-muted hover:bg-surface hover:text-text',
                            )
                          }
                        >
                          {({ isActive }) => (
                            <>
                              {isActive && !reduce && <motion.span layoutId="nav-active" className="absolute -left-2 h-4 w-0.5 rounded-full bg-text" transition={{ duration: 0.2, ease: [0.2, 0, 0, 1] }} />}
                              <i.icon className="size-4 shrink-0" aria-hidden />
                              {!sidebarCollapsed && <span className="truncate">{i.label}</span>}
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
            <Button variant="ghost" size="sm" className="w-full justify-start" onClick={toggleSidebar} aria-label={sidebarCollapsed ? 'Expand sidebar' : 'Collapse sidebar'}>
              {sidebarCollapsed ? <PanelLeftOpen className="size-4" /> : <PanelLeftClose className="size-4" />}
              {!sidebarCollapsed && 'Collapse'}
            </Button>
          </div>
        </aside>

        <div className="flex min-w-0 flex-1 flex-col">
          <header className="sticky top-0 z-10 flex h-12 items-center justify-between gap-4 border-b border-border bg-bg-base/90 px-4 backdrop-blur">
            <Breadcrumbs path={loc.pathname} />
            <div className="flex items-center gap-3">
              {me.isPending ? (
                <Skeleton className="h-8 w-40" />
              ) : orgs.length > 0 ? (
                <DM.Root>
                  <DM.Trigger asChild>
                    <Button variant="secondary" size="sm" aria-label="Switch organisation">
                      <span className="max-w-40 truncate">{active?.name ?? 'Select organisation'}</span>
                      <ChevronsUpDown className="size-3.5 text-text-faint" aria-hidden />
                    </Button>
                  </DM.Trigger>
                  <DM.Portal>
                    <DM.Content align="end" sideOffset={6} className="z-[60] min-w-56 rounded-lg border border-border-strong bg-surface-raised p-1 shadow-xl">
                      {orgs.map((o) => (
                        <DM.Item
                          key={o.id}
                          onSelect={() => {
                            setActiveOrg(o.id)
                            qc.invalidateQueries()
                          }}
                          className="flex cursor-pointer items-center justify-between gap-6 rounded-md px-2 py-1.5 text-body text-text outline-none data-[highlighted]:bg-surface"
                        >
                          <span className="truncate">{o.name}</span>
                          <span className="text-small text-text-faint">{o.role.replace('_', ' ')}</span>
                        </DM.Item>
                      ))}
                    </DM.Content>
                  </DM.Portal>
                </DM.Root>
              ) : null}
              <UserButton />
            </div>
          </header>
          <main id="main" className="mx-auto w-full max-w-[1280px] flex-1 px-4 py-6 md:px-8">
            {me.data && orgs.length === 0 && !ORG_FREE.some((p) => loc.pathname === p) ? <Onboarding /> : <Outlet />}
          </main>
        </div>
      </div>
    </TooltipProvider>
  )
}