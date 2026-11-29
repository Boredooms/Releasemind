# Milestone Plan

## Purpose

Define milestones with deliverables and acceptance evidence.

## Scope

M0–M7.

## M0 — Foundations

| Deliverable | Acceptance |
| --- | --- |
| Cargo workspace + crates skeleton | `cargo check` green; crate boundaries match [crate-architecture](../03-backend/crate-architecture.md) |
| Frontend scaffold with tokens + shell | `/login` renders; tokens match [design-tokens](../04-frontend/design-tokens.md) |
| CI: fmt, clippy, tests, typecheck | PR runs all jobs |

## M1 — Data, auth, tenancy

| Deliverable | Acceptance |
| --- | --- |
| Migrations 0001–0009 (org, users, projects, integrations, releases) | migration test passes; schema snapshot committed |
| Clerk verification + membership provisioning | signed-in request returns the caller's org; unknown sub provisioned once |
| RLS + tenant scoping | 12-resource matrix passes |

## M2 — Releases core

| Deliverable | Acceptance |
| --- | --- |
| Release CRUD, state machine, audit, outbox | transitions T1–T13 unit-tested; audit row per transition |
| Approvals + expiry sweep | approve/reject/expire tests; self-approval blocked |

## M3 — Provider integration

| Deliverable | Acceptance |
| --- | --- |
| Flagsmith adapter + mock | fault-mode tests pass |
| Apply/verify/reconcile | mismatch pauses release; drift detected |
| GitHub App + webhooks | signature tests; enrichment visible |

## M4 — Telemetry and decisions

| Deliverable | Acceptance |
| --- | --- |
| Ingest, dedupe, attribution | 500 events accepted, duplicates counted |
| Windows + metrics + guardrails | canonical healthy/regression fixtures produce pass/block |
| Synthetic generator | deterministic, labelled, refused in production |

## M5 — Frontend screens

| Deliverable | Acceptance |
| --- | --- |
| Command Center, Releases, Release Detail, Approvals | states for loading/empty/error/unknown |
| Observatory, Decisions, Flags, Incidents, Settings | lighthouse-free but a11y axe clean on 4 screens |
| 34 screens reachable | route map matches [navigation-and-routing](../04-frontend/navigation-and-routing.md) |

## M6 — Operations and hardening

| Deliverable | Acceptance |
| --- | --- |
| Deploy staging + production | readiness checklist complete |
| Alerts, dashboards, runbooks | drills executed |
| Security tests | all five pre-launch tests pass |

## M7 — Demo and documentation

| Deliverable | Acceptance |
| --- | --- |
| Demo script reproducible | steps 1–10 of [acceptance-testing](../11-testing/acceptance-testing.md) pass |
| Docs index complete, links valid | link check zero broken |
| Autopsy export | report renders with expired-telemetry case |

## Sequencing rule

A milestone's acceptance is evidence, not a date. Dates may slip; acceptance may not be skipped.

## Acceptance criteria

- All milestones M0–M5 complete before public demo.
- M6 complete before production exposure.
- M7 complete before claiming "documented and demonstrable".

## Related documents

- [dependency-map](dependency-map.md)
- [mvp-acceptance-plan](mvp-acceptance-plan.md)
