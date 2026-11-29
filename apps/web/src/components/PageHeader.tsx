import type { ReactNode } from 'react'

/** Page title row. One title per screen; the description says what the screen is for. */
export function PageHeader({ title, description, actions, eyebrow }: { title: string; description?: string; actions?: ReactNode; eyebrow?: string }) {
  return (
    <header className="mb-8 flex flex-wrap items-end justify-between gap-4">
      <div className="min-w-0">
        {eyebrow && <p className="mb-1.5 text-small text-text-faint">{eyebrow}</p>}
        <h1 className="text-h1 text-foreground">{title}</h1>
        {description && <p className="mt-1.5 max-w-2xl text-body text-muted-foreground">{description}</p>}
      </div>
      {actions && <div className="flex flex-wrap items-center gap-2">{actions}</div>}
    </header>
  )
}