import { Link, useSearchParams } from 'react-router-dom'
import { Button } from '@/components/ui/button'

const COPY: Record<number, { title: string; body: string }> = {
  403: { title: 'No access', body: 'Your role does not include the permission this page needs.' },
  404: { title: 'Page not found', body: 'The page does not exist, or you are not allowed to see it.' },
  500: { title: 'Something broke', body: 'The control plane returned an unexpected error. Try again shortly.' },
}

export function ErrorPage({ code }: { code: 403 | 404 | 500 }) {
  const [params] = useSearchParams()
  const required = params.get('required')
  const c = COPY[code]
  return (
    <div className="grid min-h-[60vh] place-items-center p-6">
      <div className="max-w-sm text-center">
        <p className="font-mono text-display text-text-faint tabular">{code}</p>
        <h1 className="mt-2 text-h1 text-text">{c.title}</h1>
        <p className="mt-2 text-body text-text-muted">{c.body}</p>
        {required && (
          <p className="mt-2 text-small text-text-faint">
            Requires <code className="font-mono text-text">{required}</code>
          </p>
        )}
        <Button asChild className="mt-6" variant="primary">
          <Link to="/app">Back to Command Center</Link>
        </Button>
      </div>
    </div>
  )
}

export function NotFound() {
  return <ErrorPage code={404} />
}

export function Forbidden() {
  return <ErrorPage code={403} />
}

export function ServerError() {
  return <ErrorPage code={500} />
}
