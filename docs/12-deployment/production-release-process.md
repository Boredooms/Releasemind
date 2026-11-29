# Production Release Process

## Purpose

Define the steps and evidence for shipping to production.

## Scope

Production deploys.

## Pre-release

| Step | Evidence |
| --- | --- |
| CI green on the SHA | workflow run link |
| Staging deploy of that SHA | staging health + smoke |
| Migration reviewed | SQL reviewed for expand-only |
| Changelog entry | release notes |
| Rollback SHA identified | previous digest recorded |

## Release

1. Announce the deploy window in the ops channel.
2. Trigger `promote` with the SHA; approve in the GitHub Environment.
3. Watch: migrations → render deploys → health checks → smoke tests.
4. Verify in the browser: sign-in, Command Center, one release detail page.
5. Confirm telemetry ingest with a single synthetic-free test event (use a test project, not production data).
6. Post the deploy note: SHA, time, operator, checks, anomalies.

## Post-release

- Watch alerts for 30 min.
- Confirm `verification_total` has no mismatches attributable to the deploy.
- If any check fails → [deployment-rollback](deployment-rollback.md).

## Release notes

Template: what changed (user-visible), what changed (internal), migrations, config changes required, known issues, rollback SHA.

## Freeze windows

No production deploys during a customer demo or an active incident. Frozen periods are announced; emergency fixes still follow the full process, only faster.

## Acceptance criteria

- Every production deploy has a note with SHA and operator.
- Pre-release table fully satisfied.
- Rollback SHA recorded before deploy.

## Related documents

- [github-actions-cd](github-actions-cd.md)
- [release-operations](../14-operations/release-operations.md)
