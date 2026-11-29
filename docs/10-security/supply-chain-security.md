# Supply Chain Security

## Purpose

Protect the build and release pipeline itself, not just its inputs.

## Scope

GitHub repository, Actions, artefacts, deployment credentials.

## Controls

| Control | Implementation |
| --- | --- |
| Branch protection | `main` requires PR, 1 review, CI green, linear history |
| Signed commits | recommended (not enforced in v1) |
| Action pinning | third-party actions pinned to a full commit SHA |
| Token scope | `GITHUB_TOKEN` read-only by default; `permissions:` block per workflow |
| No secrets in PR workflows | PR jobs never receive provider secrets; fork PRs run tests only |
| Environment protection | `production` environment requires manual approval |
| Deployment credentials | Render/Vercel API keys scoped to the needed resource; stored as environment secrets |
| Artefact integrity | images referenced by digest in production; build once per commit |
| Provenance | build logs retained; image digest recorded in the release note |
| Self-hosted runners | none (removes a large attack surface) |

## Threat scenarios

| Scenario | Mitigation |
| --- | --- |
| Compromised action tag | SHA pinning + review |
| Malicious dependency update | lockfile + audit + review |
| Stolen deploy key | least-privilege key, rotation, audit of deploys |
| PR exfiltrating secrets | secrets unavailable to PR workflows |
| Tampered image | digest pinning, single build promotion |

## Pipeline rules

1. Build once, promote the same artefact digest from staging to production.
2. Never rebuild from a branch for production.
3. No `curl | bash` in workflows.
4. Workflows declare `permissions: contents: read` unless more is required.
5. Production deploys are triggered from `main` only.

## Verification

- Workflow lint: every `uses:` has a SHA.
- Test: a fork PR cannot access repository secrets (workflow inspection).
- Deploy log records the image digest.

## Residual risk

The hosting providers (Vercel, Render, Supabase, Upstash, Clerk, Flagsmith) are trusted for their parts of the chain. Their breaches are outside our control; documented in [architecture-risks](../02-architecture/architecture-risks.md).

## Acceptance criteria

- All Actions SHA-pinned.
- Production environment protected.
- Promotion-by-digest implemented.

## Related documents

- [dependency-security](dependency-security.md)
- [secure-deployment](secure-deployment.md)
