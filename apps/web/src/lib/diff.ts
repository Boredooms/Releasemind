export type DiffLine = { kind: 'same' | 'add' | 'del'; text: string; a?: number; b?: number }

/** Line diff by longest common subsequence. Files are capped at 40 KB server-side, so O(n·m) is fine. */
export function diffLines(before: string, after: string): DiffLine[] {
  const a = before.split('\n')
  const b = after.split('\n')
  const n = a.length
  const m = b.length
  const dp: Uint32Array[] = Array.from({ length: n + 1 }, () => new Uint32Array(m + 1))
  for (let i = n - 1; i >= 0; i--) for (let j = m - 1; j >= 0; j--) dp[i][j] = a[i] === b[j] ? dp[i + 1][j + 1] + 1 : Math.max(dp[i + 1][j], dp[i][j + 1])
  const out: DiffLine[] = []
  let i = 0
  let j = 0
  while (i < n && j < m) {
    if (a[i] === b[j]) { out.push({ kind: 'same', text: a[i], a: i + 1, b: j + 1 }); i++; j++ }
    else if (dp[i + 1][j] >= dp[i][j + 1]) { out.push({ kind: 'del', text: a[i], a: i + 1 }); i++ }
    else { out.push({ kind: 'add', text: b[j], b: j + 1 }); j++ }
  }
  while (i < n) { out.push({ kind: 'del', text: a[i], a: i + 1 }); i++ }
  while (j < m) { out.push({ kind: 'add', text: b[j], b: j + 1 }); j++ }
  return out
}

/** Keeps `context` unchanged lines around each change; longer unchanged runs collapse to a marker. */
export function hunks(lines: DiffLine[], context = 3): (DiffLine | { kind: 'skip'; count: number })[] {
  const keep = new Array(lines.length).fill(false)
  lines.forEach((l, i) => {
    if (l.kind !== 'same') for (let k = Math.max(0, i - context); k <= Math.min(lines.length - 1, i + context); k++) keep[k] = true
  })
  const out: (DiffLine | { kind: 'skip'; count: number })[] = []
  let skipped = 0
  lines.forEach((l, i) => {
    if (keep[i]) {
      if (skipped) { out.push({ kind: 'skip', count: skipped }); skipped = 0 }
      out.push(l)
    } else skipped++
  })
  if (skipped) out.push({ kind: 'skip', count: skipped })
  return out
}

export function diffStats(lines: DiffLine[]) {
  return { added: lines.filter((l) => l.kind === 'add').length, removed: lines.filter((l) => l.kind === 'del').length }
}
