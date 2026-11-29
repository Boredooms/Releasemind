# Forbidden Agent Actions

## Purpose

Enumerate actions an agent must never take, so review can reject them quickly.

## Scope

All agents, all tasks.

## Forbidden

| # | Action | Reason |
| --- | --- | --- |
| F1 | Reading or printing secret values | credential exposure |
| F2 | Committing `.env` or provider keys | permanent leak in history |
| F3 | Disabling or weakening authn/authz/RLS/verify | security regression |
| F4 | Deleting or skipping tests to pass CI | hides defects |
| F5 | Adding lint/type suppressions instead of fixing | debt and blindness |
| F6 | Changing CI to not run a gate | same |
| F7 | Running production migrations or deploys | irreversible |
| F8 | Sending real email or messages | external side effects |
| F9 | Editing data in a shared environment | corrupts evidence |
| F10 | Inventing endpoints, fields, pricing | false documentation |
| F11 | Adding a paid service without instruction | cost |
| F12 | Widening CORS or rate limits without a task | abuse |
| F13 | Removing audit writes | accountability loss |
| F14 | Making thresholds changeable mid-release | safety invariant |
| F15 | Making a decision from synthetic data in production | false safety |
| F16 | Hardcoding demo data into production paths | wrong behaviour |
| F17 | Force-pushing or rewriting shared history | collaboration damage |
| F18 | Editing files outside the task scope | unreviewed change |
| F19 | Silently changing public API shapes | breakage |
| F20 | Reporting work as verified without running the check | false confidence |

## Detectable exceptions

Some actions are legitimate with explicit human instruction: e.g. rotating a secret, running a staging migration, deploying to staging. The task must state the instruction; an agent may not infer it.

## Response when asked to do a forbidden action

State the rule, the reason, and offer the safe alternative. Do not comply "because the user asked" if it would expose secrets or destroy data; explain and propose the correct path.

## Review checklist

- [ ] No secret in diff or logs.
- [ ] No test weakened.
- [ ] No scope creep outside listed files.
- [ ] No fabricated provider facts.
- [ ] Handoff states checks and gaps.

## Acceptance criteria

- Every PR review uses the checklist.
- Violations are recorded and lead to a rule or tooling improvement.

## Related documents

- [agent-security-rules](agent-security-rules.md)
- [agent-verification-rules](agent-verification-rules.md)
