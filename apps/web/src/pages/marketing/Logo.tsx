/** The mark is the product: a ladder of rising stages with one gate. */
export function Logo({ size = 22 }: { size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" aria-hidden className="shrink-0">
      <rect x="0.5" y="0.5" width="23" height="23" rx="6.5" fill="currentColor" fillOpacity="0.06" stroke="currentColor" strokeOpacity="0.22" />
      <rect x="5" y="15" width="2.6" height="4" rx="0.8" fill="currentColor" fillOpacity="0.55" />
      <rect x="9" y="12" width="2.6" height="7" rx="0.8" fill="currentColor" fillOpacity="0.7" />
      <rect x="13" y="8.5" width="2.6" height="10.5" rx="0.8" fill="currentColor" fillOpacity="0.85" />
      <rect x="17" y="5" width="2.6" height="14" rx="0.8" fill="currentColor" />
    </svg>
  )
}
