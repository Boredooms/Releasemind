import { TriangleAlert } from 'lucide-react'

/** Shown when a required public variable is missing. Names the variable, never a value. */
export function ConfigError({ missing }: { missing: string }) {
  return (
    <div className="grid min-h-screen place-items-center bg-bg-base p-6 text-text">
      <div role="alert" className="max-w-md rounded-lg border border-border-strong bg-surface p-6">
        <TriangleAlert className="mb-3 size-6 text-warning" aria-hidden />
        <h1 className="text-h2">Configuration missing</h1>
        <p className="mt-2 text-body text-text-muted">
          Set <code className="font-mono text-text">{missing}</code> in the repository <code className="font-mono">.env</code> (see <code className="font-mono">.env.example</code>) and restart the dev server.
        </p>
      </div>
    </div>
  )
}
