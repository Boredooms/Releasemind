# Data Retention

## Purpose

Define retention per data class, the purge mechanism, and the exceptions that require preservation.

## Scope

All tables. Backup retention in [backup-and-recovery](backup-and-recovery.md).

## Retention table

| Table | Hot retention | After retention | Mechanism |
| --- | --- | --- | --- |
| `organizations` | until deleted | hard delete 30 days after soft delete | job `purge_organization` |
| `users` | while a membership exists | soft delete, hard delete at 90 days | job |
| `memberships` | life of org | deleted with org | cascade (ordered) |
| `membership_invitations` | 7 days valid | purge 30 days after expiry | batch delete |
| `projects` | until deleted | hard delete 30 days after | job |
| `integrations` | until disconnected | purge 90 days after disconnect | job |
| `integration_drift` | 180 days | delete | batch purge |
| `releases` | indefinite | retained for memory | none |
| `release_changes` | with release | retained | none |
| `release_operations` | 24 months | aggregate counts retained | batch purge |
| `rollout_stages` | with release | retained | none |
| `release_policies` | with parent | release rows retained | none |
| `approvals` | 24 months | retain ids + status counts | batch purge |
| `release_decisions` | 24 months | retain summary rows | batch purge |
| `telemetry_events` | 30 days | dropped partition / batch delete | partition drop |
| `telemetry_event_ids` | 35 days | batch delete | job |
| `telemetry_windows` | 180 days | delete | batch purge |
| `incidents` | 36 months | retain counts | batch purge |
| `autopsy_reports` | with release | retained | none |
| `audit_logs` | 24 months (max 730 days) | export then purge | batch purge |
| `outbox_events` (dispatched) | 14 days | delete | batch purge |
| `outbox_dead_letters` | 90 days | operator export required | manual/job |
| `background_jobs` (completed) | 7 days | delete | batch purge |
| `background_jobs` (failed) | 90 days | delete | batch purge |
| `idempotency_keys` | 24 hours | delete | batch purge |
| `webhook_deliveries` | 30 days | delete (payload already truncated) | batch purge |
| `notification_attempts` | 90 days | delete | batch purge |

## Purge mechanics

- Run by the maintenance worker leader, daily 03:00 UTC, in batches of 5 000 with `LIMIT` in a CTE and short transactions.
- Never `TRUNCATE`, never `DELETE` without `LIMIT`.
- Skip when DB CPU > 60 % or replication lag exceeds threshold (Supabase metrics).
- Each purge writes an ops metric and a `retention.purged` system audit row with counts (organisation_id = the system org).

## Legal hold

An organisation can be marked `settings.legal_hold = true`, which suspends purge for its rows (audit, decisions, approvals). Enforcement checks the flag in the purge query per organisation.

## Tenant deletion

Organisation hard delete order (respecting FKs):

1. `outbox_events`, `background_jobs` (no FK dependency downstream)
2. `telemetry_windows`, `telemetry_events`
3. `release_operations`, `release_decisions`, `approvals`
4. `autopsy_reports`, `incidents`
5. `release_changes`, `release_flags`, `rollout_stages`, `releases`
6. `release_policies`, `integration_drift`, `integrations`
7. `api_keys`, `projects`
8. `membership_invitations`, `memberships`
9. `audit_logs` (retained unless deletion is a GDPR erasure request, then exported to the requester first)
10. `organizations`

Redis keys with the org prefix are deleted after step 9.

## Privacy interactions

- End-user identifiers are hashed at ingest; retention of hashes is limited to telemetry retention.
- Erasure requests from an organisation administrator trigger organisation deletion, not row-level surgery (no raw PII to erase beyond operator email).
- Operator email removal on request: anonymise `users.email` to `deleted+<id>@invalid` while preserving audit references.

## Monitoring

| Metric | Alert |
| --- | --- |
| Table size vs plan | > 80 % of projected capacity |
| Purge job failures | 2 consecutive |
| Retention backlog (oldest over-retained row) | > 7 days beyond policy |

## Dependencies

[database-overview](database-overview.md).

## Acceptance criteria

- Every table has a stated retention.
- Purge is batched and skips under load.
- Legal hold blocks purge (test).

## Related documents

- [data-privacy](../10-security/data-privacy.md)
- [database-operations](../14-operations/database-operations.md)
