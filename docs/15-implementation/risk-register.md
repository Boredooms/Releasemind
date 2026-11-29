# Risk Register

## Purpose

Track project risks with likelihood, impact, mitigation and owner.

## Scope

Delivery and product risks (technical architecture risks live in [architecture-risks](../02-architecture/architecture-risks.md)).

## Register

| ID | Risk | L | I | Mitigation | Owner |
| --- | --- | --- | --- | --- | --- |
| R-01 | Flagsmith shapes differ from docs, blocking live integration | H | H | adapter isolation; live verification early in M3; mock-first development | Integration |
| R-02 | Scope creep beyond 34 screens / MVP | M | H | MVP acceptance plan; out-of-scope list enforced | Product |
| R-03 | Free-tier cold starts make demos look broken | H | M | reconnecting UI, warm-up before demos, documented limitation | Frontend |
| R-04 | Metric correctness bugs undermine trust | M | H | reference fixtures, canonical numbers asserted in 3 places | Backend |
| R-05 | Clerk production domain/DNS setup delays auth | M | H | start DNS early in M1; dev instance unblocks frontend | DevOps |
| R-06 | Migration locking on large tables | L | M | expand-only, concurrent index, review | Database |
| R-07 | Outbox lag during load | M | M | backlog metrics, batching, alert A3 | Backend |
| R-08 | Single orchestrator becomes bottleneck | L | M | designed for N instances; TD-01 trigger | Backend |
| R-09 | Security regression via rushed feature | M | H | threat-model checklist, security tests, review | Security |
| R-10 | Docs drift from implementation | H | M | doc-update rule in DoD, link check, index | Docs |
| R-11 | Unverified provider claims stated as fact | M | H | UNVERIFIED labelling policy | Docs |
| R-12 | Test flakiness erodes trust in CI | M | M | quarantine policy, no arbitrary waits | QA |

L/I: H/M/L.

## Review cadence

At each milestone gate; any risk that materialises becomes an incident or a debt entry.

## Escalation

A risk turning into a blocker with no mitigation path → escalate to the decision log; do not silently accept.

## Acceptance criteria

- Every risk has an owner and mitigation.
- Register reviewed at each gate.
- Materialised risks recorded.

## Related documents

- [technical-debt-register](technical-debt-register.md)
- [architecture-risks](../02-architecture/architecture-risks.md)
