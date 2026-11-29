# Technical Debt Register

## Purpose

Record accepted debt with impact and a trigger for paying it down.

## Scope

Known shortcuts in the v1 design.

## Register

| ID | Debt | Impact | Accepted because | Pay-down trigger |
| --- | --- | --- | --- | --- |
| TD-01 | Single orchestrator instance | no horizontal scale | lock design supports N but untested | throughput > 5 commands/s |
| TD-02 | Audit hash chain not implemented | tamper evidence absent | DB grants + backups cover v1 | first enterprise customer |
| TD-03 | No read auditing | cannot trace who viewed what | not required by v1 customers | privacy requirement |
| TD-04 | Polling drift detection (15 min) | slower drift response | simplest reliable v1 | provider webhooks verified |
| TD-05 | In-process percentile sort | memory at very large windows | fine ≤ 100 k events | window > 100 k |
| TD-06 | Expired telemetry leaves report gaps | autopsy less complete | 30-day retention is a product choice | customer requests longer |
| TD-07 | No DAST in CI | less automated security | manual checks + tests | pre-GA pentest |
| TD-08 | CSP allows inline styles | weaker XSS defence | Tailwind runtime requirement | nonce-based pipeline |
| TD-09 | Experiment comparisons descriptive only | no significance | honesty over false precision | statistics design |
| TD-10 | Frontend E2E uses auth stub when no Clerk test instance | real auth flow untested automatically | test instance cost/setup | Clerk test app provisioned |
| TD-11 | Single region | regional outage = downtime | demo stage | SLA commitment |
| TD-12 | No job queue in Redis (by design) | DB load for jobs | correctness > efficiency | job volume high |
| TD-13 | Rollback executes on request; `rollback_requires_approval` (default true) is not yet enforced with a `rollback` approval | an operator with `release:rollback` can reduce exposure without a second person | reducing exposure is the safe direction; stage approvals are enforced | before the first production tenant, or any request to enforce two-person rollback |
| TD-14 | `disable_feature` rollback mode not implemented; stage 1 uses a 0 % split (ADR-026) | override stays enabled for identities matched outside the split | the adapter verifies splits only | adapter gains verified override writes on v2 environments |
| TD-15 | `chrono` is unmaintained (RUSTSEC-2026-0543), ignored in `deny.toml` | no upstream fixes for future date-time bugs | no safe upgrade exists; it is used through sqlx and every timestamp | a chrono vulnerability, or sqlx support for `jiff`/`time` across the workspace |
| TD-16 | Orchestrator and maintenance worker run as free-plan Render web services, not background workers (ADR-029) | free services sleep when idle, pausing the release loop and maintenance jobs until woken | the workspace is on the free plan, which has no background workers | the workspace moves to a paid instance type |

## Rules

- Every entry has an owner and a trigger; "someday" is not accepted.
- Debt that affects a safety invariant cannot be accepted (e.g. skipping verification).
- Register reviewed each phase gate.

## Acceptance criteria

- No undocumented shortcut in code or design.
- Triggers monitored; entries closed with evidence.

## Related documents

- [risk-register](risk-register.md)
- [architecture-risks](../02-architecture/architecture-risks.md)
