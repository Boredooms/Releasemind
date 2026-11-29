# Design Principles

## Purpose

State the UX constraints (`UX-nn`) that govern every screen and state, derived from [frontend-design](frontend-design.md).

## Scope

Principles and enforceable constraints. Visual specification in [frontend-design](frontend-design.md).

## Principles

1. **Evidence before action.** An action that changes exposure is never placed above its evidence.
2. **Explicit state over implied state.** No spinner where a progress description is possible.
3. **Consequence copy.** Every destructive control names the outcome and scope ("Disable `release_payment_v2` for all production users").
4. **No dead ends.** Every error state offers retry, back, or an explanation of who can help.
5. **Density with rhythm.** Group by meaning, separate by 12/24 px, never by shadow.
6. **Deterministic colour.** Same meaning, same colour, everywhere. Never use red for emphasis.
7. **Numbers with context.** A metric never appears without unit, window and threshold when it drives a decision.
8. **System honesty.** If data is synthetic, stale, or missing, the UI says so at the point of use.

## UX constraints

| ID | Constraint | Verification |
| --- | --- | --- |
| UX-01 | Every async view defines loading, empty, error, permission and unknown states | route checklist |
| UX-02 | All destructive actions require confirmation naming the resource | interaction test |
| UX-03 | Primary action is unique per view | design review |
| UX-04 | Approval actions require a typed or selected reason | unit test |
| UX-05 | Synthetic data is labelled at the chart and metric level | snapshot |
| UX-06 | Verification status is only green when `verified_at` present | unit test |
| UX-07 | Tables paginate; no unbounded rendering above 200 rows | performance test |
| UX-08 | Keyboard reaches every action | a11y test |
| UX-09 | Filters persist in URL | e2e test |
| UX-10 | Time shown relative + absolute tooltip | component test |
| UX-11 | No layout shift > 0.1 CLS on data load | Lighthouse budget |
| UX-12 | Errors include a stable code for support | snapshot |
| UX-13 | Charts include an accessible data alternative | a11y review |
| UX-14 | Empty states offer the next action | design review |
| UX-15 | Permissions failures explain the requirement, not just deny | e2e |

## Anti-patterns

| Anti-pattern | Why banned |
| --- | --- |
| Cards floating on gradient backgrounds | Reads as generic AI dashboard |
| Purple/blue gradient accents | Not semantic; conflicts with status colours |
| Glow/blur decoration | Reduces legibility of dense data |
| Count-up number animation | Delays reading critical values |
| Hiding errors behind toasts only | Errors must persist in the surface |
| "Auto-refresh" without indicator | Breaks the trust of the evidence timestamp |
| Disabled buttons without explanation | Users cannot resolve the block |

## Voice and copy

- Sentence case for labels; UPPERCASE only for micro labels.
- Verbs for actions, nouns for states.
- No exclamation marks. No "Oops". No emoji in product UI.
- Time: "12:04:31 UTC" in detail, "3 min ago" in lists.
- Percentages: one decimal for rates, integers for exposure.

## Dependencies

[frontend-design](frontend-design.md), [colour-system](colour-system.md).

## Acceptance criteria

- UX-01…UX-15 each map to a test or review item.
- Design review rejects any anti-pattern usage.

## Related documents

- [accessibility](accessibility.md)
- [interaction-design](interaction-design.md)
- [dashboard-design](dashboard-design.md)
