# Feature Catalog

## Purpose

Enumerate every user-visible feature with its identifier, owner, surfaces and status.

## Scope

Feature-level inventory. Requirement detail in [functional-requirements](functional-requirements.md).

## Naming

`F-<area>-<n>`: `AUTH`, `ORG`, `PRJ`, `REL`, `FSM` (Flagsmith), `TEL`, `DEC`, `APP` (approvals), `INC`, `MEM`, `EXP`, `INT`, `AUD`, `SET`.

| ID | Feature | Surface | Priority | Requirements |
| --- | --- | --- | --- | --- |
| F-AUTH-1 | Sign in with email, GitHub, Google | UI | P0 | FR-01 |
| F-AUTH-2 | Session refresh and sign out | UI | P0 | FR-01 |
| F-ORG-1 | Organisation creation and switching | UI, API | P0 | FR-02 |
| F-ORG-2 | Member invitations and role changes | UI, API | P0 | FR-02 |
| F-ORG-3 | Roles and permission matrix view | UI | P1 | FR-02 |
| F-PRJ-1 | Project CRUD | UI, API | P0 | FR-03 |
| F-PRJ-2 | Repository mapping | UI, API | P1 | FR-06 |
| F-REL-1 | Create release wizard | UI, API | P0 | FR-05, FR-08 |
| F-REL-2 | Release list and filters | UI | P0 | FR-05 |
| F-REL-3 | Release detail with stage rail | UI | P0 | FR-09 |
| F-REL-4 | Release timeline | UI, API | P0 | FR-30 |
| F-REL-5 | Risk analysis panel | UI, API | P1 | FR-07 |
| F-FSM-1 | Flagsmith connection and mapping | UI, API | P0 | FR-04 |
| F-FSM-2 | Feature inventory | UI, API | P0 | FR-11 |
| F-FSM-3 | Segment targeting editor (desired state) | UI | P1 | FR-11 |
| F-FSM-4 | Rollout configuration per stage | UI | P0 | FR-08 |
| F-FSM-5 | Verification result panel (probes) | UI, API | P0 | FR-15, FR-17 |
| F-FSM-6 | Drift indicator | UI, API | P1 | FR-16 |
| F-FSM-7 | Kill switch | UI, API | P1 | FR-21 |
| F-TEL-1 | Telemetry key management | UI, API | P1 | FR-28 |
| F-TEL-2 | Ingest single events | API | P0 | FR-22 |
| F-TEL-3 | Ingest batches | API | P0 | FR-22 |
| F-TEL-4 | Release observatory charts | UI | P0 | FR-23 |
| F-TEL-5 | Synthetic generator (demo) | UI, API | P1 | ADR-019 |
| F-DEC-1 | Decision Center list | UI, API | P0 | FR-25 |
| F-DEC-2 | Guardrail explanation panel | UI | P0 | FR-25 |
| F-DEC-3 | Pause and resume controls | UI, API | P0 | FR-26 |
| F-APP-1 | Approval queue | UI, API | P0 | FR-18 |
| F-APP-2 | Approval detail with evidence | UI, API | P0 | FR-18, FR-19 |
| F-APP-3 | Approval email notifications | Email | P1 | FR-27 |
| F-INC-1 | Incident list and detail | UI, API | P1 | FR-34 |
| F-INC-2 | Autopsy report | UI, API | P1 | FR-34 |
| F-MEM-1 | Release memory similarity | UI, API | P2 | FR-32 |
| F-EXP-1 | Experiment comparison | UI, API | P2 | FR-33 |
| F-INT-1 | Integration management | UI, API | P0 | FR-04 |
| F-INT-2 | Connection health and last verification | UI | P1 | FR-04 |
| F-AUD-1 | Audit log with filters and export | UI, API | P0 | FR-31 |
| F-SET-1 | Organisation settings | UI, API | P1 | FR-02 |
| F-SET-2 | User settings | UI | P2 | FR-01 |
| F-SET-3 | API keys | UI, API | P1 | FR-28 |
| F-OPS-1 | Health endpoints | API | P0 | FR-35 |
| F-OPS-2 | Structured logs and traces | Ops | P0 | NFR-22 |

## Feature flags for ReleaseMind itself

ReleaseMind gates its own incomplete features with Flagsmith flags in the ReleaseMind project:

| Flag | Purpose |
| --- | --- |
| `releasemind_experiments` | Experiment Lab navigation and routes |
| `releasemind_memory` | Release Memory panel |
| `releasemind_ai_explanations` | AI-generated explanations (never decisions) |
| `releasemind_synthetic_generator` | Demo telemetry generator visibility |

## Dependencies

[product-requirements](product-requirements.md).

## Acceptance criteria

- Each catalogue row appears in exactly one milestone.
- Flags used to gate ReleaseMind's own UI are declared in the ReleaseMind Flagsmith project and documented in [environment-strategy](../12-deployment/environment-strategy.md).

## Related documents

- [functional-requirements](functional-requirements.md)
- [product-roadmap](product-roadmap.md)
