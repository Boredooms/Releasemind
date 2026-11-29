# Capacity Planning

## Purpose

Know what breaks first and when, at demo and near-term scale.

## Scope

Capacity assumptions and the first bottlenecks.

## Assumptions (v1)

| Dimension | Assumed |
| --- | --- |
| Organisations | ≤ 25 |
| Projects | ≤ 100 |
| Active releases | ≤ 20 concurrent |
| Telemetry | ≤ 25 000 events/s peak (batch), ≤ 2 M events/day |
| Users | ≤ 200 |
| Approvals/day | ≤ 500 |

## Where the limits are

| Resource | Limit | First symptom |
| --- | --- | --- |
| Supabase connections | plan-dependent (~60–90) | `too many connections` |
| Telemetry insert rate | single-node Postgres write throughput | ingest p95 rises, 503 |
| Window close CPU | percentiles over large windows | close lag |
| Render instance CPU | 0.5–1 vCPU typical | command latency |
| Provider rate limits | Flagsmith/GitHub per plan | 429, breaker open |
| Upstash commands | plan limit | limiter errors |
| Email | Resend rate | delayed notifications |

## Scaling order

1. Index and query tuning (cheapest).
2. Pool sizing within plan.
3. Instance size for telemetry-engine and orchestrator.
4. Partition `telemetry_events` by month.
5. Move aggregation to a histogram approach.
6. Read replica for reporting queries.

Each step names the metric that triggers it.

## Triggers

| Metric | Threshold → action |
| --- | --- |
| Ingest p95 | > 300 ms for 1 h → tune/scale |
| DB connections | > 70 % for 30 min → re-pool |
| Window close lag | > 60 s → scale closer |
| Outbox lag | > 30 s sustained → scale orchestrator (requires lock testing) |
| Table size | `telemetry_events` > 50 GB → partition |

## Measurement

Load tests ([load-testing](../11-testing/load-testing.md)) provide the numbers; capacity claims always cite an environment and date.

## Acceptance criteria

- Bottleneck list maintained with triggers.
- No capacity claim without measurement.
- Scaling steps ordered by cost.

## Related documents

- [cost-management](cost-management.md)
- [scalability-strategy](../02-architecture/scalability-strategy.md)
