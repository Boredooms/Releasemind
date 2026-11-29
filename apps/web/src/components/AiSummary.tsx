import { motion, useReducedMotion } from 'motion/react'
import { Sparkles } from 'lucide-react'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardBody, CardHeader, CardTitle } from '@/components/ui/card'
import { ApiError } from '@/lib/api'
import { useInsight } from '@/lib/integration-queries'
import { relativeTime } from '@/lib/format'

/**
 * Advisory release summary generated from stored decisions. Labelled as AI output and metered; it never
 * changes the release. Missing configuration is reported by the API (NVIDIA_API_KEY), never faked.
 */
export function AiSummary({ releaseId }: { releaseId: string }) {
  const insight = useInsight(releaseId)
  const reduce = useReducedMotion()
  const words = insight.data?.insight.split(/(\s+)/) ?? []
  const err = insight.error instanceof ApiError ? insight.error : null
  return (
    <Card>
      <CardHeader>
        <CardTitle className="flex items-center gap-2"><Sparkles className="size-4 text-muted-foreground" aria-hidden /> AI summary</CardTitle>
        <Button size="sm" variant={insight.data ? 'ghost' : 'secondary'} loading={insight.isPending} onClick={() => insight.mutate()}>
          {insight.data ? 'Regenerate' : 'Summarise this release'}
        </Button>
      </CardHeader>
      <CardBody>
        {insight.isError ? (
          <p className="text-body text-danger">{err?.message ?? 'The summary could not be generated.'}{err?.code && <span className="ml-2 font-mono text-small text-text-faint">{err.code}</span>}</p>
        ) : insight.data ? (
          <div>
            <p className="max-w-3xl whitespace-pre-line text-body leading-6" aria-live="polite">
              {words.map((w, i) =>
                reduce ? w : (
                  <motion.span key={i} initial={{ opacity: 0, filter: 'blur(3px)' }} animate={{ opacity: 1, filter: 'blur(0px)' }} transition={{ duration: 0.25, delay: Math.min(1.2, i * 0.012) }}>{w}</motion.span>
                ),
              )}
            </p>
            <div className="mt-4 flex flex-wrap items-center gap-2 text-small text-text-faint">
              <Badge tone="warning">AI-generated · advisory only</Badge>
              <span className="font-mono">{insight.data.model}</span>
              <span>· {insight.data.based_on_decisions} decisions · {insight.data.usage.total_tokens} tokens · {insight.data.usage.latency_ms} ms · {relativeTime(insight.data.generated_at)}</span>
            </div>
          </div>
        ) : (
          <p className="text-body text-muted-foreground">A short reading of this release’s windows, decisions and incidents. It explains; it cannot approve, advance or roll back anything.</p>
        )}
      </CardBody>
    </Card>
  )
}