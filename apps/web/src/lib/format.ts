const rtf = new Intl.RelativeTimeFormat('en', { numeric: 'auto' })

export function relativeTime(iso: string | null | undefined, now = Date.now()): string {
  if (!iso) return '—'
  const diff = new Date(iso).getTime() - now
  const abs = Math.abs(diff)
  if (abs < 45_000) return 'just now'
  const units: [Intl.RelativeTimeFormatUnit, number][] = [
    ['day', 86_400_000],
    ['hour', 3_600_000],
    ['minute', 60_000],
  ]
  for (const [u, ms] of units) if (abs >= ms) return rtf.format(Math.round(diff / ms), u)
  return 'just now'
}

export function absoluteTime(iso: string | null | undefined): string {
  if (!iso) return '—'
  return new Date(iso).toLocaleString('en', { dateStyle: 'medium', timeStyle: 'short' })
}

/** Missing numbers are rendered as an em dash, never as 0. */
export function pct(v: number | null | undefined, digits = 1): string {
  return v == null || Number.isNaN(v) ? '—' : `${v.toFixed(digits)}%`
}

export function ms(v: number | null | undefined): string {
  return v == null || Number.isNaN(v) ? '—' : `${Math.round(v)} ms`
}

export function humanize(s: string): string {
  return s.replace(/[._]/g, ' ').replace(/\b\w/g, (c) => c.toUpperCase())
}

export function maskTail(s: string | null | undefined) {
  return s ? `••••${s}` : '—'
}