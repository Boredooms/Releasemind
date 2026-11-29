# User Personas

## Purpose

Give concrete, named personas that drive screen design and default behaviour.

## Scope

Five personas. Each maps to a role in [target-users](target-users.md).

## P1 — Maya, Release Captain (`release_manager`)

- **Context:** senior backend engineer at a 60-person fintech, runs two releases a week.
- **Goal:** move a change from 1 % to 10 % with evidence in under ten minutes.
- **Frustration:** rebuilding the metric picture by hand in another dashboard; chasing approvals in Slack.
- **Success signal:** one screen shows stage, evidence, blockers, and the next action.
- **Design implications:** Command Center is her home; release detail action bar is always visible; approval request is one click with a prefilled summary.

## P2 — Daniel, Approver (`approver`)

- **Context:** staff engineer on call; approves 5–15 transitions a week.
- **Goal:** decide in under 60 seconds with enough context and no ambiguity about what he is authorising.
- **Frustration:** approvals that do not state the exact percentage, environment or expiry.
- **Success signal:** approval detail shows from/to exposure, metrics vs thresholds, prior decisions, blast radius, and an explicit expiry.
- **Design implications:** approval queue sorted by expiry; decision requires a reason; approve/reject buttons show the exact outcome text.

## P3 — Priya, Platform Admin (`admin`)

- **Context:** owns integrations and policy for four teams.
- **Goal:** connect Flagsmith and GitHub once, set guardrail defaults, and never be surprised by drift.
- **Frustration:** silent integration failures discovered during an incident.
- **Success signal:** integration health is visible with last successful call, error rate and drift count.
- **Design implications:** integration pages show connection state, scopes, last verification, and a test-connection action.

## P4 — Tomás, Developer (`developer`)

- **Context:** wrote the feature; wants to know when it is fully live.
- **Goal:** see status without asking, and link his PR to the release.
- **Frustration:** not knowing whether his code is at 10 % or 100 %.
- **Success signal:** release status page readable without release-manager permissions.
- **Design implications:** read-only release view; explicit "no permission" explanations instead of hidden buttons.

## P5 — Aisha, Auditor / Viewer (`viewer`)

- **Context:** compliance review after an incident.
- **Goal:** export a chronological, immutable record of a release.
- **Frustration:** screenshots and Slack exports as evidence.
- **Success signal:** timeline with actor, timestamp, before/after state and verification result.
- **Design implications:** audit table with filters, CSV export, deep links to each event.

## Persona → screen matrix

| Screen | P1 | P2 | P3 | P4 | P5 |
| --- | --- | --- | --- | --- | --- |
| Command Center | primary | secondary | secondary | read | — |
| Release detail | primary | secondary | — | read | read |
| Decision Center | primary | primary | — | — | read |
| Approval detail | request | primary | — | — | read |
| Flagsmith Control Center | — | — | primary | read | read |
| Integration management | — | — | primary | — | read |
| Audit logs | secondary | — | secondary | — | primary |
| Release Autopsy | secondary | secondary | — | read | primary |

## Dependencies

[target-users](target-users.md), [jobs-to-be-done](jobs-to-be-done.md).

## Acceptance criteria

- Each persona's primary screen has a documented empty state and permission state.
- Interaction tests cover the approver decision path end to end.

## Related documents

- [user-journeys](user-journeys.md)
- [dashboard-design](../04-frontend/dashboard-design.md)
- [route-permissions](../04-frontend/route-permissions.md)
