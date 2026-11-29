# AI Agent Development Policy

## Purpose

Define how AI coding agents participate in building ReleaseMind: what they may do, what they must verify, and what they must never do.

## Scope

All agent-driven work on this repository.

## Principles

1. **Docs first.** Agents implement against this documentation set; if a doc is wrong, the fix is a documentation change in the same PR, not silent divergence.
2. **Small, verifiable tasks.** One task = one verifiable outcome with an explicit acceptance check.
3. **No invented APIs.** If a provider shape is `UNVERIFIED`, the agent must not hardcode it outside the adapter and must flag it.
4. **No unrequested scope.** Agents do not add features, refactors, tests for trivia, or dependencies without a task.
5. **Evidence over assertion.** "Done" means a command was run and its output seen.
6. **Human review for risk.** Security, migrations and deployment changes require human approval.

## Agent roles

The role profiles (architect, Rust, frontend, database, integration, UI/UX, QA, DevOps, security, documentation) are in [agent-workflow](agent-workflow.md) with prompts and boundaries.

## Task format

Every task follows [implementation-task-format](implementation-task-format.md): context, files, constraints, acceptance checks, out-of-scope.

## Verification obligations

See [agent-verification-rules](agent-verification-rules.md). In short: run the narrowest relevant check, report failures honestly, never weaken a test to pass.

## Security obligations

See [agent-security-rules](agent-security-rules.md) and [forbidden-agent-actions](forbidden-agent-actions.md).

## What agents must not do

- Weaken or delete tests, add lint suppressions, or `unwrap()` to silence errors.
- Commit secrets, print env values, or add telemetry that leaks PII.
- Invent endpoints, pricing or provider behaviour.
- Deploy, migrate production data, or send email without explicit human instruction.
- Edit outside the task's stated file scope.

## Review expectations

An agent PR states: what changed, why, which checks ran with results, what was not verified, and any doc updates. A PR without that summary is incomplete.

## Acceptance criteria

- Every agent task references a document and an acceptance check.
- No agent PR merges without the summary and human review for risk areas.
- Violations are recorded and lead to a policy update.

## Related documents

- [repository-context](repository-context.md)
- [agent-workflow](agent-workflow.md)
