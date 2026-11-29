# Implementation Overview

## Purpose

Explain how the documentation becomes working software: order, dependencies and definition of done.

## Scope

The build plan.

## Shape of the build

```mermaid
flowchart LR
  M0[Foundations] --> M1[Data + Auth]
  M1 --> M2[Releases core]
  M2 --> M3[Provider integration]
  M3 --> M4[Telemetry + decisions]
  M4 --> M5[Frontend screens]
  M5 --> M6[Ops + hardening]
  M6 --> M7[Docs + demo]
```

Milestones M0–M7 are defined in [milestone-plan](milestone-plan.md); sequencing constraints in [dependency-map](dependency-map.md); phases in [implementation-phases](implementation-phases.md).

## Definition of done (per milestone)

1. Acceptance checks in the milestone plan pass.
2. Tests exist for new behaviour (unit + one integration).
3. Docs updated where behaviour differs from this set.
4. No known security regression; threat model reviewed.
5. Demo journey still works end to end.

## Working rules

- Build vertical slices: schema → repository → route → UI for one capability before widening.
- Never leave the system in a state where the demo cannot run.
- Keep the outbox the only cross-service path.
- Every provider call behind the adapter.

## Discipline plans

| Area | Plan |
| --- | --- |
| Backend | [backend-implementation-plan](backend-implementation-plan.md) |
| Frontend | [frontend-implementation-plan](frontend-implementation-plan.md) |
| Database | [database-implementation-plan](database-implementation-plan.md) |
| Integrations | [integration-implementation-plan](integration-implementation-plan.md) |
| Deployment | [deployment-implementation-plan](deployment-implementation-plan.md) |
| Testing | [testing-implementation-plan](testing-implementation-plan.md) |

## Open decisions

Tracked in [open-questions](open-questions.md); risks in [risk-register](risk-register.md); debt in [technical-debt-register](technical-debt-register.md).

## Acceptance criteria

- Each milestone has explicit acceptance and evidence.
- No milestone starts before its dependencies are green.

## Related documents

- [milestone-plan](milestone-plan.md)
