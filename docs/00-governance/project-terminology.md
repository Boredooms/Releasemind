# Project Terminology

## Purpose

Fix the exact vocabulary used in code, database identifiers, API payloads and UI copy. Ambiguous vocabulary is the most common source of contract drift between services.

## Scope

Canonical nouns, verbs, enum values and casing rules. The business glossary is [glossary](glossary.md).

## Casing rules

| Context | Convention | Example |
| --- | --- | --- |
| PostgreSQL object | `snake_case`, plural tables | `rollout_stages` |
| Rust type | `PascalCase` | `RolloutStage` |
| Rust field / JSON field | `snake_case` | `target_percentage` |
| API route segment | `kebab-case`, plural resources | `/api/v1/releases/{id}/verify-flags` |
| Event type | dotted `snake_case` | `rollout.stage.authorized` |
| Env var | `SCREAMING_SNAKE_CASE` | `FLAGSMITH_ORGANIZATION_TOKEN` |
| React component | `PascalCase` | `GuardrailStatusBadge` |
| Design token | `--rm-` prefix, `kebab-case` | `--rm-surface-raised` |
| Feature flag key | `snake_case`, prefixed `release_` | `release_payment_v2` |

## Canonical nouns

| Term | Definition | NOT |
| --- | --- | --- |
| **Organisation** | Tenant boundary. Every row of tenant data has `organization_id`. | team, workspace, account |
| **Project** | A software system under release management, scoped to one organisation and one Flagsmith project mapping. | app, repo |
| **Release** | A planned production change of a project tied to one or more Flagsmith features, with stages, policy and history. | deployment, rollout |
| **Rollout stage** | One ordered exposure step (percentage + policy snapshot) inside a release. | phase, step, tier |
| **Feature** | A Flagsmith feature reference by key. ReleaseMind stores metadata, never the flag value as the source of truth. | flag record |
| **Segment** | A Flagsmith segment reference used for canary targeting. | audience, cohort |
| **Guardrail** | A deterministic threshold check over a telemetry window. | check, rule |
| **Decision** | The immutable output of guardrail evaluation: `PASS`, `BLOCK`, `UNKNOWN`. | verdict, result |
| **Approval** | A time-bound, single-use human authorisation for a specific transition. | sign-off, confirmation |
| **Verification** | Read-back of external state proving a write was applied to the intended target. | check, assert |
| **Evidence** | The telemetry window + decision + approval set that justifies a transition. | data |
| **Incident** | A production degradation correlated with a release. | outage, alert |
| **Reconciliation** | Comparison of desired vs observed Flagsmith state, producing drift records. | sync, refresh |
| **Outbox event** | Row in `outbox_events` published exactly-once-effectively to internal consumers. | queue, message |

## Canonical verbs

`create`, `analyze`, `start`, `advance`, `pause`, `resume`, `rollback`, `approve`, `reject`, `verify`, `reconcile`, `kill`.

Each verb maps 1:1 to an API action route in [release-api](../05-api/release-api.md) and to an orchestrator command in [release-orchestrator-service](../03-backend/release-orchestrator-service.md).

## Enum values (frozen)

```text
release_status: draft | analyzing | ready | running | awaiting_approval | paused
              | rolling_back | rolled_back | completed | cancelled | failed
stage_status  : pending | proposed | awaiting_approval | authorized | applying
              | verifying | active | paused | rolled_back | failed | skipped
decision      : pass | block | unknown
risk_level    : low | medium | high | critical
actor_type    : user | system | integration | worker
health_state  : healthy | degraded | critical | unknown
```

Any new enum value requires an ADR amendment and a version bump of the affected API route.

## Dependencies

[documentation-standards](documentation-standards.md).

## Acceptance criteria

- A grep for `workspace`, `team`, `flag record`, `verdict` in `docs/` returns no canonical-use hits.
- Rust enum definitions (future) parse exactly the strings above.

## Related documents

- [glossary](glossary.md)
- [database-conventions](../06-database/database-conventions.md)
- [api-design-standards](../03-backend/api-design-standards.md)
