# Agent Verification Rules

## Purpose

Define what "verified" means for agent work and how to report it.

## Scope

All agent changes.

## Rules

1. **Run the narrowest check that covers the change.** One crate's tests beat the whole workspace; one typecheck beats a full build.
2. **See the output.** Do not report a check as passing without reading its result and exit status.
3. **Never weaken to pass.** No skipped tests, no relaxed assertions, no `#[ignore]`, no `unwrap_or_default()` replacing real error handling, no `any` to silence TypeScript.
4. **Rerun after repair.** A fix invalidates earlier results for the affected files.
5. **Report what you did not run.** "Not verified: E2E (requires Clerk test instance)".
6. **Deterministic commands.** Use `--locked`/`--frozen` installs and pinned tools.
7. **No network in unit tests.** If a test needs a provider, it uses the mock.
8. **Pipes preserve status.** When filtering output, use `set -o pipefail` so a failure is not hidden.

## Check selection table

| Change | Minimum check |
| --- | --- |
| Rust logic | `cargo test -p <crate>` |
| Rust API | `cargo test -p control-plane` + clippy |
| Migration | `sqlx migrate run` on a scratch DB + schema test |
| Frontend component | `bun run test --run <file>` + typecheck |
| Frontend route | component tests + `bun run build` |
| Docs only | link check / grep for stale names |
| CI workflow | `act` dry run or a PR run, never a production deploy |

## Failure reporting

State: command, exit status, first useful error, what you changed, what you did not. Do not summarise a failure as "tests failing" without the error text.

## Claims policy

Never claim a behaviour works because it compiles. Never claim a speedup without before/after measurements. Never claim a UI looks right without viewing it (and say so when you have not).

## Acceptance criteria

- Handoff includes commands and results.
- No suppression added to pass a gate.
- Unverified areas listed explicitly.

## Related documents

- [documentation-standards](../00-governance/documentation-standards.md)
- [testing-strategy](../11-testing/testing-strategy.md)
