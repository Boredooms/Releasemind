# Implementation Phases

## Purpose

Group milestones into phases with distinct risk profiles and review needs.

## Scope

Phases 1–4.

## Phase 1 — Skeleton (M0)

| Aspect | Value |
| --- | --- |
| Output | compiling workspace, empty services, frontend shell |
| Risk | low |
| Review | code review only |
| Exit | CI green, tokens rendered |

## Phase 2 — Correctness core (M1–M3)

| Aspect | Value |
| --- | --- |
| Output | tenancy, releases, state machine, outbox, provider apply/verify |
| Risk | **high** — data model and invariants |
| Review | architecture + security review; migration review |
| Exit | invariant tests green, mismatch pauses a release |

This is the phase where mistakes are most expensive. Prefer slower, tested work over speed.

## Phase 3 — Evidence (M4–M5)

| Aspect | Value |
| --- | --- |
| Output | telemetry pipeline, decisions, all screens |
| Risk | medium — metric correctness and UX honesty |
| Review | QA + design review; metric fixture review |
| Exit | canonical fixtures produce pass/block/unknown; 34 screens reachable |

## Phase 4 — Operability (M6–M7)

| Aspect | Value |
| --- | --- |
| Output | deployments, alerts, runbooks, demo, complete docs |
| Risk | medium — deployment and secrets |
| Review | security + ops review; readiness checklist |
| Exit | readiness checklist complete, demo reproducible |

## Phase gates

Each phase ends with a written review noting: what was built, what deviated from docs, what debt was accepted, and the next phase's preconditions.

## Parallelism

Within Phase 2, the telemetry schema and provider adapter can start after migrations exist. Within Phase 3, screens can be built against generated types before the pipeline is complete.

## Acceptance criteria

- Phase gate notes exist for each transition.
- High-risk phase has explicit security review.
- Debt accepted in a phase is recorded.

## Related documents

- [milestone-plan](milestone-plan.md)
- [risk-register](risk-register.md)
