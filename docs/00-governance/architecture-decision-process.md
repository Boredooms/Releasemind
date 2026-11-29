# Architecture Decision Process

## Purpose

Define how architectural decisions are proposed, decided, recorded, amended and superseded, so that no agent or engineer changes the architecture silently.

## Scope

All decisions that affect more than one service, the data model, a provider boundary, or a security control. Trivial implementation choices (naming a local variable, choosing `thiserror` in one crate) do not need an ADR.

## When an ADR is required

- Adding, removing or merging a deployable service.
- Changing a provider (Flagsmith, Clerk, Supabase, Upstash, Render, Vercel, Resend, Better Stack).
- Changing a state transition or guardrail semantics.
- Changing a tenant-isolation mechanism.
- Adding infrastructure the principles forbid (Kubernetes, Kafka, ClickHouse…).
- Changing an event contract in a breaking way.

## ADR lifecycle

```mermaid
stateDiagram-v2
    [*] --> Proposed
    Proposed --> Accepted: architecture owner approves
    Proposed --> Rejected: rationale recorded
    Accepted --> Amended: additive edit with dated note
    Accepted --> Superseded: replacement ADR accepted
    Superseded --> [*]
    Rejected --> [*]
```

Status values: `Proposed`, `Accepted`, `Amended`, `Superseded`, `Rejected`.

## Template

```text
# ADR-NNN — Title

Status: Proposed | Accepted | Superseded by ADR-XXX
Date: YYYY-MM-DD
Deciders: <role names>

## Context
## Decision
## Alternatives considered
## Consequences
## Security impact
## Operational impact
## Future reconsideration criteria
```

Numbers are never reused. The register lives at [adr/README.md](../adr/README.md).

## Decision record requirements

| Section | Must contain |
| --- | --- |
| Context | Constraints that force a decision, with links |
| Decision | A single normative statement, present tense |
| Alternatives | At least two, each with the reason it lost |
| Consequences | Positive, negative, and what becomes harder |
| Security impact | New trust boundaries, secrets, data exposure |
| Operational impact | Deploy, monitoring, on-call, cost |
| Reconsideration | Observable trigger, not a date |

## Agent rule

An agent that believes a decision is wrong MUST:

1. Stop implementing the affected area.
2. Write a `Proposed` ADR describing the change and its consequences.
3. Report the blocker in its hand-off.

An agent MUST NOT implement an alternative architecture and document it afterwards. See [agent-verification-rules](../13-ai-agents/agent-verification-rules.md).

## Dependencies

[documentation-standards](documentation-standards.md), [architecture-principles](../02-architecture/architecture-principles.md).

## Acceptance criteria

- Every ADR contains all eight sections.
- No two accepted ADRs contradict each other without one being marked superseded.
- Every service-boundary change in [service-boundaries](../02-architecture/service-boundaries.md) cites an ADR.

## Related documents

- [adr/README.md](../adr/README.md)
- [architecture-decisions](../02-architecture/architecture-decisions.md)
- [documentation-versioning](documentation-versioning.md)
