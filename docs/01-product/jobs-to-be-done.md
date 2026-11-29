# Jobs To Be Done

## Purpose

Express user intent as jobs, with the outcome and the product surface that satisfies it.

## Scope

Product-level jobs. Screen-level interactions live in [screens](../04-frontend/screens/command-center.md).

## Job stories

### J1 — Establish release context

*When* I have a change ready for production, *I want* the release to be linked to its PRs, commits and flags, *so that* everyone sees the same change scope.

- Surface: Create release wizard → release detail.
- Done when: release shows commit range, changed files summary, risk level and mapped Flagsmith feature.

### J2 — Control exposure safely

*When* I start a rollout, *I want* exposure to increase only in configured stages, *so that* a regression affects a small population.

- Surface: Rollout configuration, release detail stage rail.
- Done when: Flagsmith segment percentage equals the active stage and is verified.

### J3 — Know whether it is healthy

*When* a stage runs, *I want* an explicit health decision for that stage, *so that* I do not infer health from dashboards.

- Surface: Release Observatory, Decision Center.
- Done when: decision is `PASS`, `BLOCK` or `UNKNOWN` with per-guardrail values.

### J4 — Get authorisation

*When* a stage requires approval, *I want* a precise request routed to an approver with expiry, *so that* the transition is legitimate and auditable.

- Surface: Approval detail, email notification.
- Done when: approval recorded with actor, timestamp, target percentage and reason.

### J5 — Apply the change for real

*When* approval is granted, *I want* the provider configuration updated and verified, *so that* "done" means done.

- Surface: Flagsmith Control Center, release timeline.
- Done when: observed state equals desired state, recorded as `flagsmith.state.verified`.

### J6 — Stop the bleeding

*When* guardrails fail, *I want* the release to pause automatically and offer a policy-defined rollback, *so that* impact does not grow while people discuss.

- Surface: Decision Center, incident detail.
- Done when: stage paused, `rollout.paused` audited, rollback path displayed with its approval requirement.

### J7 — Explain what happened

*When* an incident is over, *I want* a reconstructed timeline with correlated metrics, *so that* the review is factual.

- Surface: Release Autopsy.
- Done when: report includes release window, failing guardrail, exposure at failure, approvals and actions.

### J8 — Learn across releases

*When* I plan a new release, *I want* similar past releases and their outcomes, *so that* I set stricter thresholds where history says so.

- Surface: Release Memory, risk panel in create release.
- Done when: at least three comparable historical releases are shown with outcome and failure mode.

## Job → requirement map

| Job | Requirements |
| --- | --- |
| J1 | FR-05, FR-06, FR-07 |
| J2 | FR-10, FR-11, FR-12 |
| J3 | FR-22, FR-23, FR-24, FR-25 |
| J4 | FR-18, FR-19 |
| J5 | FR-14, FR-15 |
| J6 | FR-20, FR-21, FR-26 |
| J7 | FR-30, FR-31 |
| J8 | FR-32 |

## Dependencies

[user-personas](user-personas.md).

## Acceptance criteria

- Every job has a "done when" statement testable in an E2E test.
- No job requires a capability outside [feature-catalog](feature-catalog.md).

## Related documents

- [use-cases](use-cases.md)
- [functional-requirements](functional-requirements.md)
