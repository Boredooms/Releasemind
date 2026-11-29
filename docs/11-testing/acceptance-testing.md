# Acceptance Testing

## Purpose

Define how product acceptance is demonstrated per milestone.

## Scope

Manual + scripted acceptance against staging.

## Format

Each acceptance item states: action, expected observable result, evidence artefact (screenshot, audit row, API response). Items come from [acceptance-criteria](../01-product/acceptance-criteria.md) and the milestone plan.

## Demo script (canonical)

1. Sign in; organisation `PayFlow` exists.
2. Project `proj_payflow` with Flagsmith + GitHub connected.
3. Create `Payment Engine V2` (`rel_payments_v2_001`), feature `release_payment_v2`.
4. Risk analysis shows medium risk with GitHub change context.
5. Start → 1 % applied, verified by provider read.
6. Generate healthy telemetry (1 000 events) → decision `pass`.
7. Request 10 % → approver receives email → approve.
8. Generate regression telemetry → `block` → release paused.
9. Rollback to 5 % → provider verified at 5 %.
10. Open autopsy → timeline, evidence, decisions, gaps.

Each step is also an E2E test where practical (E1–E18); the manual run confirms the visible UI, email and provider state.

## Sign-off

| Role | Confirms |
| --- | --- |
| Product | behaviour matches specification |
| Engineering | data and audit correct |
| Security | no new exposure in the flow |

Recorded as a milestone note with date, participants and any deviations.

## Failure handling

A failed acceptance item blocks the milestone. It is either fixed or the specification is amended with an ADR/decision note — never waved through.

## Evidence storage

Screenshots and API captures attached to the milestone note (not committed to the repo if they contain customer-like data; use demo data only).

## Acceptance criteria

- Every milestone has a completed script with evidence.
- Deviations documented.
- Failed others do not proceed to production deploy.

## Related documents

- [mvp-acceptance-plan](../15-implementation/mvp-acceptance-plan.md)
- [production-readiness-checklist](../12-deployment/production-readiness-checklist.md)
