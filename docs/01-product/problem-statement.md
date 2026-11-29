# Problem Statement

## Purpose

Define the specific, evidenced problems ReleaseMind solves, so that scope decisions can be tested against them.

## Scope

Problem framing only. Solutions belong to [functional-requirements](functional-requirements.md).

## Problem 1 — Release evidence is not preserved

Teams know a rollout "looked fine" but cannot reconstruct the metrics window, the threshold in force at the time, who approved, or what exact flag configuration was live. Post-incident analysis takes hours and produces guesses.

**Consequence:** repeated regressions, slow incident reviews, no learning loop.

## Problem 2 — Approval is informal and unauditable

Approval happens in Slack or a PR comment. It is not bound to a specific exposure percentage, expires never, and can be re-used by a different actor later.

**Consequence:** an unapproved or stale approval advances a protected stage; auditors cannot verify the control.

## Problem 3 — Telemetry is not attributed to the change

Application dashboards show service-wide error rates. They cannot answer "is *this* feature at *this* exposure level healthy?" Mixing V1 and V2 outcomes hides regressions at low exposure.

**Consequence:** low-traffic canaries pass by accident; regressions are found at 50 % or later.

## Problem 4 — Flag configuration drifts from intent

Someone toggles a flag in the provider dashboard during an incident and never reverts. The rollout system believes exposure is 10 % while production is at 100 %.

**Consequence:** unreviewed exposure; impossible rollback reasoning.

## Problem 5 — Missing data is treated as healthy

Dashboards display "0 errors" when no events arrived. Guardrails without sample-sufficiency rules pass on empty windows.

**Consequence:** silent failures advance.

## Problem 6 — Rollback is unsafe or unavailable

Rolling back a flag is not equivalent to rolling back a change. Without a documented policy, teams either roll back too late or disable a feature that cannot recover state.

**Consequence:** prolonged incidents, or data damage from naive rollback.

## Problem framing table

| Problem | Evidence in product | Requirement |
| --- | --- | --- |
| Lost evidence | Release timeline is reconstructed manually | FR-30 release timeline, FR-31 audit |
| Informal approval | Approval not bound to stage/percentage | FR-18 approvals, FR-19 expiry |
| Unattributed telemetry | Service metrics used for feature decisions | FR-22 attribution, FR-24 sample sufficiency |
| Drift | Provider state differs from intent | FR-15 read-back, FR-16 drift |
| Empty = healthy | No `UNKNOWN` decision state | FR-25 decision enum |
| Unsafe rollback | No policy for irreversible change | FR-20 rollback policy |

## Dependencies

[product-overview](product-overview.md).

## Acceptance criteria

- Each problem has at least one functional requirement and one acceptance test.
- No requirement exists that solves none of the problems above (or a clearly stated new one).

## Related documents

- [functional-requirements](functional-requirements.md)
- [user-personas](user-personas.md)
- [competitive-landscape](competitive-landscape.md)
