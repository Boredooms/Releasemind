import { useEffect, useState } from 'react'

/** Seconds until `expiresAt`, never negative. Pure so it can be tested without timers. */
export function remainingSeconds(expiresAt: string, now: number): number {
  return Math.max(0, Math.floor((Date.parse(expiresAt) - now) / 1000))
}

/** 86 400 → "24:00:00"; 3 725 → "01:02:05". */
export function formatHms(s: number): string {
  const h = Math.floor(s / 3600)
  const m = Math.floor((s % 3600) / 60)
  const sec = s % 60
  return [h, m, sec].map((n) => String(n).padStart(2, '0')).join(':')
}

/**
 * Live TTL countdown for a pending approval. The bar is the share of the TTL left
 * (requested → expires). Reaching zero says so; the server's sweep makes it official.
 */
export function Countdown({ requestedAt, expiresAt, now: fixedNow }: { requestedAt: string; expiresAt: string; now?: number }) {
  const [tick, setNow] = useState(() => Date.now())
  const now = fixedNow ?? tick
  useEffect(() => {
    if (fixedNow != null) return
    const t = setInterval(() => setNow(Date.now()), 1000)
    return () => clearInterval(t)
  }, [fixedNow])
  const total = Math.max(1, Math.floor((Date.parse(expiresAt) - Date.parse(requestedAt)) / 1000))
  const left = remainingSeconds(expiresAt, now)
  const share = Math.min(1, left / total)
  return (
    <div className="min-w-36" aria-label={left === 0 ? 'Expired' : `Expires in ${formatHms(left)}`}>
      <div className="flex items-baseline justify-between gap-2">
        <span className={`tabular font-mono text-small ${left === 0 ? 'text-danger' : share < 0.1 ? 'text-warning' : 'text-text'}`} data-testid="ttl">
          {left === 0 ? 'expired' : formatHms(left)}
        </span>
        <span className="text-small text-text-faint">of {formatHms(total)}</span>
      </div>
      <div className="mt-1 h-1 rounded-full bg-surface-raised" aria-hidden>
        <div className={`h-1 rounded-full ${share < 0.1 ? 'bg-warning' : 'bg-text-muted'}`} style={{ width: `${share * 100}%` }} />
      </div>
    </div>
  )
}
