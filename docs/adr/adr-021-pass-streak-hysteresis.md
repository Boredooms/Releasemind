# ADR-021: Pass-streak hysteresis for automatic stage advance

## Status
Accepted — 2026-11-29.

## Context
The guardrail engine decides `pass`, `block` or `unknown` per closed window ([guardrail-engine](../08-release-management/guardrail-engine.md)). With `auto_advance = true` a single passing window could authorise the next stage. A window can pass by chance: low traffic at a small exposure can hide a real regression in one sample. The specification defines no hysteresis, so the behaviour was undefined.

## Decision
- Automatic advance requires **2 consecutive `pass` decisions for the same stage** (`PASS_STREAK_REQUIRED = 2`).
- A single `block` window pauses the release and opens an incident immediately. There is no confirmation delay for blocking.
- An `unknown` window (insufficient samples, missing metric, stale or synthetic evidence in production) **resets the pass streak**; the next `pass` starts a streak of one.
- The streak is computed from `release_decisions` ordered by `window_end`, so it is derived from audited evidence and survives restarts.
- The rule applies only to automatic advance. A release that requires approval still requests approval after one `pass`, because a human then reviews the evidence.
- Stage windows start when a stage is activated (a provider read-back matched). A release has no open window before that. This is intended: there is no evidence to evaluate for exposure that is not yet verified.

## Rationale
- Blocking is asymmetric on purpose: a false block costs a human a look, a false pass costs user exposure.
- Resetting on `unknown` keeps "missing evidence is never healthy" true across windows.
- The constant is small so a 5-minute window still advances within 10 minutes of healthy traffic.

## Consequences
| Positive | Negative |
| --- | --- |
| One lucky window cannot advance a rollout | auto-advance is at least one window slower |
| Streak is recomputable from stored decisions | the constant is not yet per-policy configurable |

Rejected: a time-based dwell (adds a clock to a pure evaluation), per-policy streak length in v1 (no demand, adds a snapshot field), applying the streak to manual approval (the approver is the confirmation).

## Related
- [guardrail-engine](../08-release-management/guardrail-engine.md)
- [aggregation-windows](../09-observability/aggregation-windows.md)
- [open-questions](../15-implementation/open-questions.md)
- [ADR-020](adr-020-ai-analysis-boundaries.md)