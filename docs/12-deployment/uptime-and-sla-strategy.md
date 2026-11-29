# Uptime and SLA Strategy

## Purpose

State what availability is promised and how it is measured.

## Scope

Service commitments.

## Honest position (v1)

ReleaseMind v1 runs on free/low tiers with single instances and no multi-region failover. An enterprise SLA is **not** offered. What is offered:

| Commitment | Value | Caveat |
| --- | --- | --- |
| API availability target | 99.0 % monthly (internal SLO) | excludes announced maintenance and provider outages |
| Cold-start tolerance | up to 60 s | documented UX behaviour |
| Release evidence correctness | no stage advances unverified | a hard invariant, not a percentage |
| Incident communication | within 1 business hour during working hours | no 24/7 on-call in v1 |

## Measurement

Availability = successful `/health/ready` probes / total probes, measured externally by Better Stack, monthly. Internal dashboards may differ; the external measurement is authoritative.

## Exclusions

- Provider outages (Flagsmith, Clerk, Supabase, Upstash, Render, Vercel, Resend).
- Customer misconfiguration (invalid token, missing business metric).
- Announced maintenance windows.

## Path to a real SLA

| Step | Requirement |
| --- | --- |
| Paid tiers, 2+ instances per service | horizontal availability |
| Multi-region DB read replica | regional failure tolerance |
| 24/7 on-call | response commitments |
| Status page | public communication |
| Load-tested capacity plan | headroom proof |

Until these exist, the product states "demo/beta availability" and does not advertise an SLA.

## Customer-visible status

`/api/v1/system-status` plus a public status note in the app. No fabricated green status: `unknown` is displayed when probes fail.

## Acceptance criteria

- No SLA claimed beyond what measurement supports.
- Availability measured externally.
- Roadmap to SLA documented.

## Related documents

- [service-level-objectives](../14-operations/service-level-objectives.md)
- [uptime-monitoring](../09-observability/uptime-monitoring.md)
