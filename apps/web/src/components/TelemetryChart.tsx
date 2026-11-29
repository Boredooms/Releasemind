import { Area, CartesianGrid, ComposedChart, Line, ReferenceArea, ReferenceLine, ResponsiveContainer, Tooltip, XAxis, YAxis } from 'recharts'

export interface WindowPoint {
  t: string
  /** null means unknown. It is never plotted as zero. */
  value: number | null
  sufficient?: boolean
}

interface Props {
  title: string
  unit: string
  points: WindowPoint[]
  threshold?: number
  height?: number
}

/**
 * Chart series use neutral tokens plus status tokens. Unknown windows break the line and draw a
 * hatched band, so a gap can never be mistaken for a healthy zero.
 */
export function TelemetryChart({ title, unit, points, threshold, height = 220 }: Props) {
  const data = points.map((p, i) => ({ i, label: p.t, value: p.value }))
  const unknownRanges = data.filter((d) => d.value == null).map((d) => [d.i - 0.5, d.i + 0.5] as const)
  const known = data.filter((d) => d.value != null).length
  return (
    <figure aria-label={`${title} chart`} className="w-full">
      <figcaption className="mb-2 flex items-center justify-between text-small text-text-muted">
        <span>{title}</span>
        <span className="tabular text-text-faint">
          {known}/{data.length} windows known
        </span>
      </figcaption>
      <div style={{ height }}>
        <ResponsiveContainer width="100%" height="100%">
          <ComposedChart data={data} margin={{ top: 8, right: 8, bottom: 0, left: 0 }}>
            <defs>
              <pattern id="unknown-hatch" width="6" height="6" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
                <line x1="0" y1="0" x2="0" y2="6" stroke="var(--rm-text-faint)" strokeWidth="1" />
              </pattern>
              <linearGradient id="area-fill" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0%" stopColor="var(--rm-text-muted)" stopOpacity={0.25} />
                <stop offset="100%" stopColor="var(--rm-text-muted)" stopOpacity={0} />
              </linearGradient>
            </defs>
            <CartesianGrid stroke="var(--rm-border)" vertical={false} />
            <XAxis
              dataKey="i"
              type="number"
              domain={[-0.5, data.length - 0.5]}
              ticks={data.map((d) => d.i)}
              tickFormatter={(i: number) => data[i]?.label ?? ''}
              stroke="var(--rm-text-faint)"
              tickLine={false}
              axisLine={false}
              fontSize={11}
            />
            <YAxis stroke="var(--rm-text-faint)" tickLine={false} axisLine={false} fontSize={11} width={48} unit={unit} />
            <Tooltip
              contentStyle={{ background: 'var(--rm-surface-raised)', border: '1px solid var(--rm-border-strong)', borderRadius: 8, fontSize: 12 }}
              labelStyle={{ color: 'var(--rm-text-muted)' }}
              labelFormatter={(i) => data[Number(i)]?.label ?? ''}
              formatter={(v) => (v == null ? 'unknown' : `${v}${unit}`)}
            />
            {unknownRanges.map(([a, b]) => (
              <ReferenceArea key={a} x1={a} x2={b} fill="url(#unknown-hatch)" fillOpacity={0.5} ifOverflow="visible" />
            ))}
            {threshold != null && (
              <ReferenceLine
                y={threshold}
                stroke="var(--rm-danger)"
                strokeDasharray="4 4"
                label={{ value: `limit ${threshold}${unit}`, fill: 'var(--rm-danger)', fontSize: 11, position: 'insideTopRight' }}
              />
            )}
            <Area type="monotone" dataKey="value" stroke="none" fill="url(#area-fill)" connectNulls={false} isAnimationActive={false} />
            <Line type="monotone" dataKey="value" stroke="var(--rm-text)" strokeWidth={2} dot={{ r: 3, fill: 'var(--rm-text)' }} connectNulls={false} isAnimationActive={false} />
          </ComposedChart>
        </ResponsiveContainer>
      </div>
    </figure>
  )
}
