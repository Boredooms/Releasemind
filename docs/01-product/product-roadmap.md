# Product Roadmap

## Purpose

Sequence capability delivery so each milestone produces a demonstrable, testable slice.

## Scope

Delivery horizons. Phase mechanics are in [implementation-phases](../15-implementation/implementation-phases.md).

## Milestone sequence

```mermaid
flowchart LR
  M0[M0 Foundation] --> M1[M1 Identity and tenancy]
  M1 --> M2[M2 Release domain]
  M2 --> M3[M3 Flagsmith integration]
  M3 --> M4[M4 Telemetry and guardrails]
  M4 --> M5[M5 Frontend control centre]
  M5 --> M6[M6 GitHub and observability]
  M6 --> M7[M7 Deployment and hardening]
  M7 --> M8[M8 Advanced intelligence]
```

| Milestone | Outcome | Key deliverables | Exit test |
| --- | --- | --- | --- |
| M0 | Repository and pipeline exist | Cargo workspace, Vite app shell, CI, migrations harness, docker-compose | CI green on empty change |
| M1 | Users and tenants | Clerk JWT verification, organisations, memberships, RBAC, `/me` | Two-account isolation test |
| M2 | Releases exist offline | Schema, state machine, stages, policies, approvals model, outbox | State machine property tests |
| M3 | Real Flagsmith control | Adapter, segment write, read-back, probes, drift | Live 1 % write verified |
| M4 | Evidence pipeline | Ingest, windows, metrics, guardrails, synthetic generator | Healthy/regression decisions |
| M5 | Product usable | All core screens wired to APIs | Demo script steps 1–10 |
| M6 | Change context and ops | GitHub App, webhooks, risk scoring, OTel, monitors | Webhook duplicate test, trace visible |
| M7 | Deployed | Vercel + Render + Supabase + Upstash + Clerk prod config | Production smoke test |
| M8 | Intelligence | Autopsy, Memory, experiments, AI explanations | Autopsy report on demo incident |

## Quarter view

| Quarter | Focus | Adds |
| --- | --- | --- |
| Q1 | M0–M3 | Working orchestrator against real Flagsmith |
| Q2 | M4–M5 | Complete demo-able product |
| Q3 | M6–M7 | Production deployment with monitoring |
| Q4 | M8 | Intelligence layer and polish |

## Deferred, with trigger

| Item | Trigger to schedule |
| --- | --- |
| Multi-provider flag adapters | Second customer requiring non-Flagsmith provider |
| ClickHouse / time-series DB | > 50 M telemetry events/month or > 2 s window query |
| Kafka | Outbox throughput > 1 k events/s sustained |
| Billing | First paid customer |
| SSO/SAML | Enterprise deal requirement |
| Self-hosted distribution | Security review requiring on-prem |

## Dependencies

[mvp-definition](mvp-definition.md), [milestone-plan](../15-implementation/milestone-plan.md).

## Acceptance criteria

- Each milestone has an exit test executable without manual interpretation.
- Deferred items state a measurable trigger, not a date.

## Related documents

- [implementation-phases](../15-implementation/implementation-phases.md)
- [risk-register](../15-implementation/risk-register.md)
- [technical-debt-register](../15-implementation/technical-debt-register.md)
