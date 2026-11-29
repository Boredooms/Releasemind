# GitHub Actions CI

## Purpose

Define the continuous integration pipeline and its gates.

## Scope

PR and `main` builds.

## Jobs

| Job | Runs | Depends on |
| --- | --- | --- |
| `rust-fmt-clippy` | `cargo fmt --check`, `cargo clippy -- -D warnings` | — |
| `rust-test` | `cargo nextest run` (unit) | fmt/clippy |
| `rust-integration` | nextest with Postgres + Redis services | fmt/clippy |
| `sqlx-check` | `cargo sqlx prepare --check` | — |
| `frontend-lint-typecheck` | `bun run lint`, `bun run typecheck` | — |
| `frontend-test` | `bun run test --run` | lint |
| `contract-drift` | regenerate OpenAPI + ts-rs, `git diff --exit-code` | rust build |
| `docker-build` | build each image (no push on PR) | rust-test |
| `secret-scan` | gitleaks | — |
| `dependency-audit` | `cargo audit`, `bun audit`, licence check | — |
| `e2e` (main only) | Playwright against a composed stack | all above |

## Concurrency

`concurrency: ci-${{ github.ref }}` with `cancel-in-progress: true` so pushes supersede runs.

## Caching

| Cache | Key |
| --- | --- |
| Cargo registry + `target` | `Cargo.lock` hash |
| Bun install | `bun.lockb` hash |
| Playwright browsers | version |

## Permissions

```yaml
permissions:
  contents: read
```

No workflow gets write permissions on PRs. Secrets are unavailable to PRs from forks.

## Service containers

```yaml
services:
  postgres:
    image: postgres:16
    env: { POSTGRES_PASSWORD: postgres, POSTGRES_DB: releasemind_test }
    options: >-
      --health-cmd "pg_isready -U postgres" --health-interval 5s
      --health-timeout 5s --health-retries 10
  redis:
    image: redis:7-alpine
```

## Rules

1. Every `uses:` is pinned to a commit SHA.
2. No `continue-on-error` on quality gates.
3. Test failures must show the failing test name in the summary.
4. `sqlx-check` prevents runtime query failures from offline compilation drift.
5. Contract drift is a hard failure, and the fix is to commit regenerated artefacts.

## Timing targets

| Job | Target |
| --- | --- |
| fmt/clippy | < 3 min |
| unit | < 5 min |
| integration | < 8 min |
| frontend | < 5 min |
| e2e | < 10 min |

## Acceptance criteria

- All jobs required for merge.
- SHA-pinned actions.
- Caches effective (warm run < 12 min total).

## Related documents

- [github-actions-cd](github-actions-cd.md)
- [testing-strategy](../11-testing/testing-strategy.md)
