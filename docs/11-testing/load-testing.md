# Load Testing

## Purpose

Define load targets, tooling and pass criteria.

## Scope

Backend services and ingest.

## Targets

| Endpoint | Target | Notes |
| --- | --- | --- |
| `GET /releases` | 200 rps, p95 < 200 ms | 1 000 rows per org |
| `POST /telemetry/events` (single) | 400 rps, p95 < 100 ms | |
| `POST /telemetry/batches` (500) | 50 rps ≈ 25 000 events/s, p95 < 400 ms | |
| `POST /releases/{id}/advance` | 5 rps, p95 < 800 ms | provider round-trip dominates |
| Window close job | 100 windows < 10 s | |
| Orchestrator command | p95 < 2 s incl. verification | |

These are demo-scale targets chosen to be provable on Render's free/low tiers; they are **not** claims of production capacity.

## Tooling

`k6` scripts in `tests/load/`, run against staging with the provider mock (real provider would rate-limit and pollute state). Scenarios: steady, ramp, spike, soak (30 min).

## Pass criteria

1. p95 within target.
2. Error rate < 0.1 % excluding intentional 429.
3. No DB pool exhaustion (max wait < 100 ms).
4. Outbox lag stays < 10 s during ingest load.
5. Memory stable during soak (no growth > 10 %).

## Interpretation rules

- Report the actual environment (CPU, plan, instance count) with every result.
- A result without a baseline is not evidence: record before/after for any optimisation.
- Do not compare numbers across instance sizes.

## Known bottlenecks

| Bottleneck | Mitigation |
| --- | --- |
| Window close CPU (percentiles) | index + in-memory sort; switch to histogram above 100 k events |
| Outbox relay single leader | batch size tuning; partitioning by org is a later step |
| Provider rate limits | respect `Retry-After`; queue commands |

## Scheduled runs

Nightly smoke load (5 min, 20 % of target) on staging; full scenario before each milestone.

## Acceptance criteria

- Targets documented and measured.
- Results stored with environment metadata.
- No optimisation claimed without before/after numbers.

## Related documents

- [capacity-planning](../14-operations/capacity-planning.md)
- [chaos-testing](chaos-testing.md)
