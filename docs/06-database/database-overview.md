# Database Overview

## Purpose

Describe the PostgreSQL database: provider, topology, table inventory, ownership and the entity relationship model.

## Scope

Whole schema at a map level. Table detail in sibling documents.

## Provider

Supabase managed PostgreSQL. ReleaseMind uses **only** the PostgreSQL capability: no Supabase Auth, Storage, Realtime or Edge Functions. Authentication is Clerk ([ADR-006](../adr/adr-006-clerk-authentication.md)); the host is an implementation detail recorded in [ADR-004](../adr/adr-004-supabase-postgresql.md).

Connection rules:

- Application: pooled connection string (`DATABASE_URL`), transaction pooling, `sslmode=require`.
- Migrations: direct/session connection (`DATABASE_DIRECT_URL`).
- Pool: min 2, max 10 per service; statement timeout 5 s OLTP, 30 s maintenance.

## Table inventory

| Table | Owner service | Purpose | Detail |
| --- | --- | --- | --- |
| `organizations` | control-plane | tenant root | [organisations-schema](organisations-schema.md) |
| `users` | control-plane | operator identity | [users-and-memberships-schema](users-and-memberships-schema.md) |
| `memberships` | control-plane | role grants | same |
| `membership_invitations` | control-plane | pending invites | same |
| `projects` | control-plane | software systems | [projects-schema](projects-schema.md) |
| `api_keys` | control-plane | telemetry credentials | [api-keys-schema](api-keys-schema.md) |
| `integrations` | control-plane | provider connections | [integrations-schema](integrations-schema.md) |
| `integration_drift` | maintenance-worker | desired/observed diffs | [integrations-schema](integrations-schema.md) |
| `releases` | control-plane (create), orchestrator (state) | release lifecycle | [releases-schema](releases-schema.md) |
| `release_changes` | integration-ingress | PR/commit links | same |
| `release_flags` | control-plane | feature mapping | same |
| `release_operations` | orchestrator | provider operation records | same |
| `rollout_stages` | control-plane, orchestrator | stage ladder | [rollout-stages-schema](rollout-stages-schema.md) |
| `release_policies` | control-plane | guardrail + approval config | [release-policies-schema](release-policies-schema.md) |
| `approvals` | control-plane | authorisations | [approvals-schema](approvals-schema.md) |
| `release_decisions` | orchestrator | guardrail outcomes | same |
| `telemetry_events` | telemetry-engine | raw events | [telemetry-schema](telemetry-schema.md) |
| `telemetry_windows` | telemetry-engine | aggregates | same |
| `incidents` | control-plane, orchestrator | degradations | [incidents-schema](incidents-schema.md) |
| `autopsy_reports` | control-plane | generated reports | same |
| `audit_logs` | all | immutable history | [audit-schema](audit-schema.md) |
| `outbox_events` | all | durable events | [outbox-schema](outbox-schema.md) |
| `outbox_dead_letters` | all | failed events | same |
| `background_jobs` | all, maintenance claims | scheduled work | [background-jobs-schema](background-jobs-schema.md) |
| `idempotency_keys` | control-plane | request dedupe | [database-conventions](database-conventions.md) |
| `webhook_deliveries` | integration-ingress | raw webhook records | [integrations-schema](integrations-schema.md) |
| `notification_attempts` | maintenance-worker | email delivery | [approvals-schema](approvals-schema.md) |

## Entity relationship model

```mermaid
erDiagram
  organizations ||--o{ memberships : has
  organizations ||--o{ projects : owns
  organizations ||--o{ audit_logs : scopes
  users ||--o{ memberships : holds
  organizations ||--o{ membership_invitations : issues
  projects ||--o{ integrations : connects
  projects ||--o{ releases : contains
  projects ||--o{ api_keys : issues
  projects ||--o{ release_policies : defaults
  releases ||--o{ release_changes : includes
  releases ||--o{ release_flags : targets
  releases ||--o{ rollout_stages : defines
  releases ||--o{ approvals : requires
  releases ||--o{ release_decisions : records
  releases ||--o{ release_operations : performs
  releases ||--o{ telemetry_windows : aggregates
  releases ||--o{ incidents : causes
  rollout_stages ||--o{ approvals : for
  rollout_stages ||--o{ telemetry_windows : scopes
  telemetry_events }o--|| releases : attributes
  incidents ||--o| autopsy_reports : produces
  organizations ||--o{ outbox_events : emits
  organizations ||--o{ background_jobs : queues
```

## Design rules

1. Every tenant table has `organization_id uuid NOT NULL` with FK and an index.
2. Primary keys are `uuid` (UUIDv7 for time-ordered inserts).
3. Timestamps are `timestamptz`, default `now()`.
4. Money is `numeric(14,2)`; percentages are `smallint` (0–100); rates are `numeric(6,4)` representing 0–1 (or percent with explicit column comment).
5. Enums are Postgres `text` with `CHECK` constraints (migration-friendly; avoids `ALTER TYPE` locks).
6. JSONB only for provider payload snapshots and audit diffs, never for queryable domain fields.
7. No cross-tenant foreign keys: every FK path includes `organization_id` verification in the query layer.

## Sizing baseline

| Table | Rows at 12 months (demo) | Growth driver |
| --- | --- | --- |
| releases | 2 400 | per project |
| telemetry_events | 500 M at 2 M/day | volume; partition-ready |
| telemetry_windows | 1.2 M | one per stage window |
| audit_logs | 3 M | per transition |
| outbox_events | 5 M (pruned 14 d) | per transition |

## Dependencies

[migrations-strategy](migrations-strategy.md).

## Acceptance criteria

- Every table has an owning service and an index on `organization_id`.
- ER diagram matches the schema documents (reviewed per migration).
- No table exists in the database without a document here.

## Related documents

- [row-level-security](row-level-security.md)
- [indexes-and-performance](indexes-and-performance.md)
- [data-retention](data-retention.md)
