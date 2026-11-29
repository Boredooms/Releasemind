# Monitoring Runbooks

## Purpose

Define the health checks an operator performs and how to read the dashboards.

## Scope

Routine monitoring.

## Daily (10 minutes)

| Check | Healthy | Action if not |
| --- | --- | --- |
| All `/health/ready` | 200 | [failure-runbooks#service-down](failure-runbooks.md#service-down) |
| `system-status` | `ok` | investigate degraded component |
| Outbox lag | < 30 s | #outbox-lag |
| Dead letters | 0 new | #dead-letter |
| Failed jobs (24 h) | < 5, none repeated | inspect job type |
| Verification mismatches | 0 | #verification-failure |
| Active releases | paused count explained | contact owners if unexplained |
| Error rate | < 1 % 5xx | #service-down |

## Reading a release dashboard

| Signal | Interpretation |
| --- | --- |
| `unknown` decisions | insufficient samples or missing metric — expected on low traffic, not an error |
| `paused` | requires a human; check reason (approval, block, drift, kill) |
| Windows closing late | evidence freshness problem |
| `source: synthetic` | demo data; never evidence |

## Weekly

- Log volume per service vs budget.
- Top 10 log messages (look for new warning classes).
- Dependency update status.
- Backup completion.
- Releases stuck in `applying`/`verifying` > 10 min.

## Monthly

- SLO/error-budget review.
- Alert quality: which alerts fired, which were noise.
- Access review.
- Cost review.

## Dashboard ownership

Each dashboard names an owner and the metrics it must show. A dashboard without an owner is deleted rather than left to rot.

## Escalation

If a check fails and the runbook does not resolve it in 30 minutes, escalate to the incident process with the evidence collected so far.

## Acceptance criteria

- Daily checklist completed on business days (recorded).
- Every dashboard owned.
- No metric displayed without a defined healthy range.

## Related documents

- [alerting](../09-observability/alerting.md)
- [service-level-objectives](service-level-objectives.md)
