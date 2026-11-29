# Dependency Map

## Purpose

Show what must exist before what, so work is not blocked or built twice.

## Scope

Implementation ordering.

## Map

```mermaid
flowchart TD
  A[Schema + conventions] --> B[Repositories]
  B --> C[Auth + tenancy]
  C --> D[Release state machine]
  D --> E[Audit + outbox]
  E --> F[Provider adapter]
  F --> G[Apply/verify]
  G --> H[Telemetry ingest]
  H --> I[Windows + guardrails]
  I --> J[Decisions]
  J --> K[Frontend release flows]
  D --> L[Approvals]
  L --> K
  E --> M[Notifications]
  M --> L
```

## Hard dependencies

| Item | Requires |
| --- | --- |
| Any query | migrations + conventions |
| Any route | auth extractor + tenant scope |
| Provider write | adapter + idempotent operation key |
| Advance | fresh decision + verified state |
| Decision | window closed + metrics |
| Metrics | ingest + attribution |
| Approval email | Resend integration + template |
| UI release screen | API contract generated types |

## Soft dependencies (can be parallel)

| Pair | Note |
| --- | --- |
| Command Center UI / telemetry pipeline | UI can render fixtures before the pipeline exists |
| GitHub enrichment / core release flow | enrichment is additive |
| Drift detection / advanced approval rules | drift can land after approvals |

## Anti-dependencies (must not be built)

| Tempting shortcut | Why not |
| --- | --- |
| Redis queue for provider commands | breaks outbox ordering and recovery (ADR-009) |
| Direct provider write from control-plane | breaks single-writer and verification |
| Client-side permission checks | security |
| Aggregating metrics in the frontend | inconsistent evidence |

## Critical path

`schema → repository → state machine → outbox → adapter → apply/verify → telemetry → windows → decisions → advance`. Everything else is parallelisable.

## Acceptance criteria

- No task starts with an unmet hard dependency.
- Anti-dependencies are called out in reviews.
- Critical path reflected in milestone order.

## Related documents

- [milestone-plan](milestone-plan.md)
