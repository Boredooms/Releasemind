# Scalability Strategy

## Purpose

State current capacity assumptions, the first bottlenecks in order, and the specific change that removes each one.

## Scope

Scaling of the five services, database access patterns and telemetry volume.

## Baseline capacity (demo, single instance each)

| Dimension | Assumed | Headroom |
| --- | --- | --- |
| Active organisations | 10 | 100× |
| Releases per month | 200 | 50× |
| Telemetry events/day | 2 M | 10× before partitioning |
| API rps (sustained) | 20 | 5× per instance |
| Provider writes/min | 30 | Flagsmith plan-dependent |
| Outbox events/min | 200 | 5× |

## Bottleneck order

| Order | Bottleneck | Threshold | Mitigation |
| --- | --- | --- | --- |
| 1 | Orchestrator provider calls | > 30 writes/min | horizontal scale with per-release advisory lock; provider rate limits govern |
| 2 | `telemetry_events` table size | > 50 M rows | monthly partitions + retention drop |
| 3 | Window aggregation CPU | > 60 % sustained | move aggregation to dedicated worker; pre-aggregate per minute |
| 4 | Outbox lag | > 60 s | add consumer instances; shard by `organization_id` |
| 5 | DB connections | pool exhaustion | PgBouncer (Supabase pooler) + smaller pools |
| 6 | Timeline queries | > 250 ms p95 | covering index + cursor pagination (already) |
| 7 | Frontend bundle | > 250 KB gz | route-level code splitting |

## Scaling units

| Service | Stateless? | Scale method | Constraint |
| --- | --- | --- | --- |
| control-plane | yes | replicas | none |
| integration-ingress | yes | replicas | GitHub delivery ordering not required |
| telemetry-engine | yes (ingest); leader-locked (windows) | replicas for ingest | one window worker via Redis/DB leader lock |
| release-orchestrator | effectively yes | replicas | advisory lock serialises per release |
| maintenance-worker | no | single leader | leader lock |

## Telemetry partitioning plan

When `telemetry_events` exceeds 50 M rows:

1. Convert to `PARTITION BY RANGE (occurred_at)` monthly.
2. Create partitions 2 months ahead via maintenance job.
3. Drop partitions past retention with `DETACH PARTITION` then delete.
4. Keep `telemetry_windows` unpartitioned (small).

Trigger is measured, not assumed; recorded in [capacity-planning](../14-operations/capacity-planning.md).

## Cost-aware scaling

Prefer vertical instance size changes on Render before adding replicas for the orchestrator, since provider rate limits dominate. Frontend scales free on Vercel CDN.

## What we deliberately do not do

- No read replicas in v1 (reads are cheap; staleness complicates verification).
- No sharding by organisation in v1 (single DB adequate to 100× current load).
- No multi-region active-active (verification semantics require one writer region).

## Load test targets

| Test | Target |
| --- | --- |
| API mixed read/write | 50 rps for 5 min, p95 < 400 ms |
| Telemetry burst | 5 000 events in 10 s, zero loss, p95 < 500 ms |
| Outbox drain | 1 000 pending events processed < 60 s |
| Concurrent releases | 10 releases advancing simultaneously, no deadlock |

## Dependencies

[capacity-planning](../14-operations/capacity-planning.md).

## Acceptance criteria

- Each bottleneck has a measured trigger and a prepared migration.
- Load tests exist for all four target scenarios.

## Related documents

- [load-testing](../11-testing/load-testing.md)
- [indexes-and-performance](../06-database/indexes-and-performance.md)
- [cost-management](../14-operations/cost-management.md)
