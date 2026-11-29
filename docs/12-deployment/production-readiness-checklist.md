# Production Readiness Checklist

## Purpose

Gate the first production deploy and every major milestone.

## Scope

Whole platform.

## Platform

- [ ] Five services deployed, healthy, one orchestrator instance
- [ ] Migrations applied from CI, app role least-privilege
- [ ] Connection pooling configured (`statement_cache_size=0`)
- [ ] Health endpoints: ready/deep/system-status behave per spec
- [ ] Heartbeats visible for workers
- [ ] Alerts A1–A12 configured with runbooks
- [ ] Logs JSON, no secrets, volume within budget
- [ ] Traces sampled; orchestrator at 100 %

## Security

- [ ] TLS on all hosts; HSTS enabled
- [ ] Clerk production instance, issuer match verified
- [ ] Cross-tenant matrix passes in production config
- [ ] Webhook secret set; unsigned request returns 401
- [ ] No secret in the frontend bundle
- [ ] Provider tokens encrypted at rest
- [ ] Rate limits active with Redis; fallback tested
- [ ] Audit append-only grants verified

## Product

- [ ] Demo journey completed in production with demo data
- [ ] Approval email delivered and links work
- [ ] Synthetic telemetry refused in production
- [ ] Rollback and kill switch exercised
- [ ] Autopsy shows timeline and evidence

## Operations

- [ ] Deploy and rollback rehearsed
- [ ] Backup restore drill executed
- [ ] On-call contact and escalation documented
- [ ] Incident templates ready
- [ ] Status page or status messaging defined

## Sign-off

| Role | Name | Date |
| --- | --- | --- |
| Engineering | | |
| Security | | |
| Product | | |

## Acceptance criteria

- All boxes checked or explicitly waived with a recorded reason.
- Sign-off recorded before production exposure to customers.

## Related documents

- [acceptance-testing](../11-testing/acceptance-testing.md)
- [uptime-and-sla-strategy](uptime-and-sla-strategy.md)
