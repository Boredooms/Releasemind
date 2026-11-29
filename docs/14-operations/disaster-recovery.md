# Disaster Recovery

## Purpose

Define recovery objectives and procedures for catastrophic loss.

## Scope

Loss of database, region, or provider account.

## Objectives

| Scenario | RTO | RPO |
| --- | --- | --- |
| Single service failure | 15 min | 0 |
| Database corruption | 4 h | ≤ 24 h (backup) or PITR |
| Provider (Supabase) regional outage | 24 h | provider-dependent |
| Accidental data deletion by operator | 4 h | ≤ 24 h |
| Compromised credentials | 1 h to revoke, 24 h to fully rotate | 0 |

These are honest targets for a demo-stage product on single instances; they are not customer SLAs.

## Procedures

| Scenario | Steps |
| --- | --- |
| Service down | redeploy / restart; [deployment-rollback](../12-deployment/deployment-rollback.md) |
| DB corruption | pause workers → restore → integrity check → resume |
| Region outage | provision a new Supabase project in another region, restore, repoint `DATABASE_URL`, redeploy |
| Credential compromise | revoke at provider → rotate → audit usage → notify |
| Total loss | rebuild from git + migrations + latest backup |

## Prerequisites that must exist before an emergency

- [ ] Latest backup verified restorable (drill executed)
- [ ] Secret inventory with names and owners (values in the providers)
- [ ] Access to all provider accounts by ≥ 2 people
- [ ] This runbook printed/offline accessible
- [ ] DNS access documented

## Communication

SEV1 with data impact: notify affected organisations within 72 h of confirmation, with facts, scope, and actions. See [data-privacy](../10-security/data-privacy.md).

## Testing

Quarterly restore drill and one annual tabletop exercise walking through "database unrecoverable" to find missing dependencies.

## Acceptance criteria

- RTO/RPO documented and realistic.
- Restore drill executed before GA.
- Tabletop exercise recorded with gaps.

## Related documents

- [backup-and-restore](../12-deployment/backup-and-restore.md)
- [incident-management](incident-management.md)
