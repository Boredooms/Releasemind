# Operational Overview

## Purpose

Describe how ReleaseMind is run day to day: what is monitored, what is routine and what is an incident.

## Scope

Platform operations (not the customer's release operations, which are the product).

## Operating model (v1)

| Aspect | Reality |
| --- | --- |
| Team | small; no 24/7 on-call |
| Coverage | business hours response; alerts queue overnight |
| Environments | staging + production |
| Deploy cadence | as needed, gated by review |
| Data scale | demo/beta |

This is stated plainly so operational promises match capability.

## Routine calendar

| Cadence | Activity |
| --- | --- |
| Daily | check alerts, error budget, failed jobs, dead letters |
| Weekly | log volume, dependency updates, backup status, stuck releases |
| Monthly | access review, cost review, restore spot-check |
| Quarterly | restore drill, secret rotation (internal, webhook), runbook review |

## Document map

| Topic | Document |
| --- | --- |
| Incidents | [incident-management](incident-management.md) |
| Runbooks | [monitoring-runbooks](monitoring-runbooks.md), [failure-runbooks](failure-runbooks.md) |
| Database | [database-operations](database-operations.md) |
| Redis | [redis-operations](redis-operations.md) |
| Integrations | [integration-operations](integration-operations.md) |
| Release support | [release-operations](release-operations.md) |
| DR | [disaster-recovery](disaster-recovery.md) |
| Maintenance | [production-maintenance](production-maintenance.md) |
| SLOs | [service-level-objectives](service-level-objectives.md) |
| Capacity | [capacity-planning](capacity-planning.md) |
| Cost | [cost-management](cost-management.md) |

## Operating principles

1. Truthful states: `unknown` is displayed, never hidden.
2. Pause before guessing.
3. Every action is audited.
4. Runbooks are tested, not aspirational.
5. If a customer's release is affected, communicate in product terms.

## Related documents

- [incident-response](../09-observability/incident-response.md)
