# Non-Functional Requirements

## Purpose

Set measurable quality attributes: performance, availability, security, durability, operability and cost.

## Scope

`NFR-01` to `NFR-24`. Applies to all services unless scoped.

## Performance

| ID | Requirement | Measurement |
| --- | --- | --- |
| NFR-01 | p95 latency of read endpoints ≤ 200 ms at 50 rps | Better Stack synthetic + OTel histogram |
| NFR-02 | p95 latency of write endpoints ≤ 400 ms excluding provider calls | OTel span `http.server` |
| NFR-03 | Telemetry batch ingest of 500 events ≤ 300 ms | Load test |
| NFR-04 | Guardrail evaluation of one window ≤ 50 ms pure compute | Unit benchmark |
| NFR-05 | Timeline query for 500 events ≤ 250 ms | EXPLAIN + integration test |
| NFR-06 | Frontend LCP ≤ 2.5 s on 4G, initial JS ≤ 250 KB gzip | Lighthouse CI budget |

## Availability and durability

| ID | Requirement |
| --- | --- |
| NFR-07 | Control plane target availability 99.5 % monthly |
| NFR-08 | Telemetry ingestion tolerates one instance restart with zero data loss for accepted batches |
| NFR-09 | No accepted release transition is lost after a worker crash (outbox + DB) |
| NFR-10 | Committed data survives single-instance loss; RPO ≤ 5 min (Supabase PITR, see [backup-and-recovery](../06-database/backup-and-recovery.md)) |
| NFR-11 | RTO ≤ 60 min documented restore procedure |

## Consistency

| ID | Requirement |
| --- | --- |
| NFR-12 | All release state changes are serialisable per release (row lock or advisory lock) |
| NFR-13 | Provider state is reconciled within 15 min of divergence |
| NFR-14 | Duplicate webhook delivery has no additional effect |
| NFR-15 | Two concurrent approvals for one stage result in exactly one consumption |

## Security

| ID | Requirement |
| --- | --- |
| NFR-16 | All traffic TLS 1.2+ |
| NFR-17 | Secrets encrypted at rest with versioned keys; no secret in logs |
| NFR-18 | Cross-tenant access attempts always return 404, never 403 with existence leakage |
| NFR-19 | Webhook signature verification precedes any parsing side effect |
| NFR-20 | Dependency vulnerability response per [vulnerability-response](../10-security/vulnerability-response.md) |

## Operability

| ID | Requirement |
| --- | --- |
| NFR-21 | Every service exposes `/health/live` and `/health/ready`; ready fails if DB unreachable |
| NFR-22 | Structured JSON logs with `trace_id`, `span_id`, `organization_id`, `release_id` where applicable |
| NFR-23 | Graceful shutdown completes in-flight requests within 25 s and stops outbox claims |
| NFR-24 | Any production error maps to a documented error code in [api-errors](../05-api/api-errors.md) |

## Cost

| ID | Requirement |
| --- | --- |
| NFR-C1 | Demo environment operates inside free tiers of all providers (see [cost-management](../14-operations/cost-management.md)) |
| NFR-C2 | Log volume per service ≤ 500 MB/month at demo traffic |
| NFR-C3 | Telemetry retention 30 days hot, 180 days aggregated (see [data-retention](../06-database/data-retention.md)) |

## Accessibility and UX quality

| ID | Requirement |
| --- | --- |
| NFR-U1 | WCAG 2.2 AA for all interactive surfaces |
| NFR-U2 | Full keyboard operation of release actions and approvals |
| NFR-U3 | Every async surface has loading, empty, error and permission states |

## Dependencies

[architecture-principles](../02-architecture/architecture-principles.md).

## Acceptance criteria

- Each NFR has a measurement method and an owning checkpoint (CI gate, monitor or review).
- Cost constraints reconcile with [cost-management](../14-operations/cost-management.md).

## Related documents

- [resilience-strategy](../02-architecture/resilience-strategy.md)
- [service-level-objectives](../14-operations/service-level-objectives.md)
- [observability-overview](../09-observability/observability-overview.md)
