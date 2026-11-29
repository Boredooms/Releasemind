# Implementation Task Format

## Purpose

Standardise how work is handed to an agent so it is unambiguous and verifiable.

## Scope

Every implementation task.

## Template

```text
TASK: <one sentence outcome>

CONTEXT
- Spec: <docs/... links>
- Current behaviour: <what exists>
- Stack touchpoints: <crates / routes / tables / components>

SCOPE (files that may change)
- <path> — <what changes>

CONSTRAINTS
- Must not change: <invariants, schemas, public routes>
- Follow: <doc that defines style/contract>

ACCEPTANCE (must all hold)
- [ ] <command> exits 0 and <observable result>
- [ ] <test name> passes
- [ ] <doc updated if behaviour changed>

OUT OF SCOPE
- <explicit non-goals>

RISK
- Security: <yes/no> — <why>
- Migration: <yes/no> — <expand-only?>
- Deploy: <yes/no>
```

## Rules

1. One outcome per task. If it needs "and", split it.
2. Acceptance must be observable, not "code looks right".
3. Scope lists files; an agent editing outside them must stop and ask.
4. Invariants are copied, not referenced vaguely — the agent may not have read them.
5. Risk flags determine whether human review blocks the merge.

## Example

```text
TASK: Reject advance when the window has fewer than the minimum samples.

CONTEXT
- Spec: docs/09-observability/sample-sufficiency.md
- Current: advance accepts any closed window with pass.

SCOPE
- crates/domain/src/guardrail.rs — add sufficiency check
- services/control-plane/src/routes/releases.rs — map to 409 unknown_evidence

ACCEPTANCE
- [ ] cargo test -p domain guardrail exits 0
- [ ] advance_returns_409_when_insufficient passes
- [ ] docs/09-observability/sample-sufficiency.md unchanged (already correct)

OUT OF SCOPE: UI messaging changes.

RISK: none (no schema, no deploy).
```

## Anti-patterns

- "Improve error handling" (unbounded).
- "Make tests pass" (invites weakening).
- Acceptance phrased as a code change rather than a behaviour.

## Acceptance criteria

- Every task has all five sections.
- Acceptances are runnable.
- Risk flags present even when "no".

## Related documents

- [agent-workflow](agent-workflow.md)
