# Agent Workflow

## Purpose

Define the working loop for agents and the ten role profiles.

## Scope

Process and roles.

## Loop

```mermaid
flowchart LR
  R[Read task + docs] --> P[Plan smallest change]
  P --> I[Implement]
  I --> V[Verify]
  V -->|fail| I
  V -->|pass| S[Summarise + hand off]
```

Rules: read before writing; change the fewest files; verify with the narrowest command; stop when the acceptance check passes.

## Task intake checklist

1. Which document specifies this?
2. Which files are in scope?
3. What is the acceptance check (command + expected output)?
4. What must not change?
5. Is it a risk area (security, migration, deploy)? → request human review.

## Role profiles

| Role | Owns | Must not |
| --- | --- | --- |
| Principal architect | boundaries, ADRs, cross-service contracts | write feature code silently changing architecture |
| Rust engineer | services, crates, migrations access layer | change schemas without a migration |
| Frontend engineer | screens, components, state | invent tokens or colours outside the design system |
| Database engineer | schemas, indexes, RLS, migrations | destructive migrations in one step |
| Integration engineer | providers, webhooks, adapters | hardcode unverified provider shapes outside adapters |
| UI/UX engineer | layout, flows, accessibility | add decorative effects outside the design language |
| QA engineer | tests, fixtures, scenarios | weaken assertions to pass |
| DevOps engineer | pipelines, envs, monitoring | deploy production without approval |
| Security reviewer | threat model, controls, reviews | approve with an unexplained exception |
| Documentation reviewer | consistency, links, terminology | rewrite product decisions unilaterally |

## Handoff format

```text
Changed: <files>
Why: <one sentence>
Checks: <command → result>
Not verified: <explicit list>
Docs updated: <paths or none>
Risks: <or none>
```

## Escalation

Stop and ask when: the spec conflicts with itself, a provider shape is unknown and cannot be isolated, a change requires a destructive migration, or a check fails for reasons outside the task.

## Acceptance criteria

- Every agent session ends with a handoff in this format.
- Risk areas always route to a human.
- No silent scope expansion.

## Related documents

- [agent-guidelines](agent-guidelines.md)
- [implementation-task-format](implementation-task-format.md)
