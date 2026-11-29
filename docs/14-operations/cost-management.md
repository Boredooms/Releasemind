# Cost Management

## Purpose

Track and constrain running costs without inventing provider prices.

## Scope

Operational cost management.

## Cost centres

| Area | Driver | Control |
| --- | --- | --- |
| Render | service count, instance hours | 5 services, 1 instance each, free/low tiers |
| Vercel | builds, bandwidth | one project, preview builds limited |
| Supabase | DB size, connections | 30-day telemetry retention |
| Upstash | commands, memory | TTL-bound keys |
| Clerk | MAU | invite-only demo users |
| Flagsmith | seats/projects | one demo project |
| Resend | emails | transactional only, no marketing |
| Better Stack | log/trace volume | sampling + retention |
| GitHub Actions | minutes | caching, path filters |

> Prices are **not** stated here. Provider pricing changes; the source of truth is each provider's current pricing page, checked when budgeting (last reviewed 2026-11-28).

## Budget practice

1. Set a monthly ceiling per provider in the provider's own dashboard where supported.
2. Review actuals monthly against the ceiling.
3. Any new paid service requires an explicit decision (recorded), not a default.

## Cost-per-value questions

| Question | Healthy answer |
| --- | --- |
| Are we paying for idle instances? | scale to zero where possible (workers on free tier) |
| Is telemetry retention justified? | 30 days raw is the product's evidence window |
| Are logs proportionate? | volume targets per service |
| Is the demo the only workload? | yes in v1 |

## Growth triggers

| Signal | Action |
| --- | --- |
| DB > 50 % of plan storage | review retention, partition |
| Emails > plan quota | verify no retry loop |
| Logs > budget | tighten sampling, drop verbose fields |

## Acceptance criteria

- No hardcoded prices in docs or code.
- Monthly review recorded.
- Any new service has a recorded decision.

## Related documents

- [observability-cost-control](../09-observability/observability-cost-control.md)
- [capacity-planning](capacity-planning.md)
