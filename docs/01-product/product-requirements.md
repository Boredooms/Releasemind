# Product Requirements

## Purpose

Provide the requirement hierarchy and the identifiers used across documents, tests and milestones.

## Scope

Requirement taxonomy, prioritisation scheme and traceability. The requirement bodies are in [functional-requirements](functional-requirements.md) and [non-functional-requirements](non-functional-requirements.md).

## Requirement taxonomy

| Prefix | Class | Owner document |
| --- | --- | --- |
| `FR-nn` | Functional | [functional-requirements](functional-requirements.md) |
| `NFR-nn` | Non-functional | [non-functional-requirements](non-functional-requirements.md) |
| `SEC-nn` | Security control | [security-overview](../10-security/security-overview.md) |
| `DR-nn` | Reliability / degradation | [failure-handling](../02-architecture/failure-handling.md) |
| `UX-nn` | Design constraint | [design-principles](../04-frontend/design-principles.md) |
| `TEST-nn` | Required test scenario | [testing-strategy](../11-testing/testing-strategy.md) |

## Priority scheme

| Priority | Meaning | MVP |
| --- | --- | --- |
| P0 | Release cannot ship without it | required |
| P1 | Required for a credible demo | required |
| P2 | Valuable, deferrable | post-MVP |
| P3 | Roadmap | not scheduled |

## Traceability chain

```mermaid
flowchart LR
  P[Problem] --> FR[FR / NFR]
  FR --> AC[Acceptance criteria]
  AC --> T[Test scenario]
  T --> M[Milestone]
  M --> D[Deliverable]
```

Every `FR` MUST declare: surface (API, UI, worker), the service that implements it, the table it writes, and the tests that prove it. A requirement without a test is a defect in this document set.

## Requirement register (summary)

| ID | Requirement | Priority | Service |
| --- | --- | --- | --- |
| FR-01 | Clerk JWT verification on every protected route | P0 | control-plane |
| FR-02 | Organisation provisioning and membership roles | P0 | control-plane |
| FR-03 | Project CRUD scoped to organisation | P0 | control-plane |
| FR-04 | Integration connection (Flagsmith, GitHub) with encrypted secrets | P0 | control-plane |
| FR-05 | Release creation with change references | P0 | control-plane |
| FR-06 | GitHub change ingestion (PR/commit) | P1 | integration-ingress |
| FR-07 | Deterministic change-risk scoring | P1 | release-orchestrator |
| FR-08 | Rollout stage definition and ordering | P0 | control-plane |
| FR-09 | Release state machine enforcement | P0 | release-orchestrator |
| FR-10 | Stage proposal and approval request | P0 | release-orchestrator |
| FR-11 | Flagsmith segment percentage update | P0 | release-orchestrator |
| FR-12 | Idempotent provider operations | P0 | release-orchestrator |
| FR-13 | Outbox-based event delivery | P0 | all services |
| FR-14 | Desired/observed state persistence | P0 | release-orchestrator |
| FR-15 | Read-back verification of provider writes | P0 | release-orchestrator |
| FR-16 | Drift detection and reconciliation | P1 | maintenance-worker |
| FR-17 | Identity evaluation probes | P1 | release-orchestrator |
| FR-18 | Approval objects bound to a transition | P0 | control-plane |
| FR-19 | Approval expiry and single use | P0 | release-orchestrator |
| FR-20 | Rollback policy with approval requirement | P0 | release-orchestrator |
| FR-21 | Kill switch path | P1 | control-plane |
| FR-22 | Telemetry ingestion with attribution | P0 | telemetry-engine |
| FR-23 | Windowed metric aggregation | P0 | telemetry-engine |
| FR-24 | Sample sufficiency gate | P0 | telemetry-engine |
| FR-25 | Deterministic guardrail evaluation | P0 | release-orchestrator |
| FR-26 | Automatic pause on `BLOCK` | P0 | release-orchestrator |
| FR-27 | Email notifications via Resend | P1 | maintenance-worker |
| FR-28 | API key issuance for telemetry | P1 | control-plane |
| FR-29 | Rate limiting per tenant and key | P0 | all public APIs |
| FR-30 | Release timeline API | P0 | control-plane |
| FR-31 | Append-only audit log | P0 | all services |
| FR-32 | Release Memory similarity query | P2 | control-plane |
| FR-33 | Experiment comparison | P2 | telemetry-engine |
| FR-34 | Incident records and autopsy report | P1 | control-plane |
| FR-35 | Health endpoints (live/ready) | P0 | all services |

## Dependencies

[feature-catalog](feature-catalog.md).

## Acceptance criteria

- Every FR appears in a milestone in [milestone-plan](../15-implementation/milestone-plan.md).
- Every FR has at least one `TEST-` scenario or automated test reference.

## Related documents

- [functional-requirements](functional-requirements.md)
- [acceptance-criteria](acceptance-criteria.md)
- [testing-strategy](../11-testing/testing-strategy.md)
