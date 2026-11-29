# Sample Sufficiency

## Purpose

Prevent decisions from being made on too little data.

## Scope

The `sufficient` computation and its effect on decisions.

## Rule

```text
sufficient = (count_total >= minimum_sample_count)
```

Evaluated per window, per stage, using the stage's effective minimum (override or policy).

## Why it is not enough on its own

A 100-event window at 1 % exposure may contain zero failures simply because failures are rare, not because the change is safe. Sufficiency is therefore a **floor**, and the guardrail evaluator also requires:

- at least one non-null value for each protected metric;
- the window to be closed;
- the window's source to be acceptable ([synthetic-telemetry](synthetic-telemetry.md)).

## Thresholds

| Setting | Default | Guidance |
| --- | --- | --- |
| `minimum_sample_count` | 100 | below 50 the UI warns |
| Effective minimum | policy or stage override | may only be raised after start |

## Outcomes

| Condition | Decision |
| --- | --- |
| `count_total < minimum` | `unknown` (`reason: insufficient_samples`) |
| metric null despite enough events | `unknown` (`reason: metric_missing`) |
| sufficient + all thresholds pass | `pass` |
| sufficient + any threshold fails | `block` |

## Low-traffic strategies

1. Extend the window (up to 3×).
2. Lower the stage percentage less aggressively (go 1 % → 2 %).
3. Accept `unknown` and require explicit human approval with a documented rationale (`approval.evidence_insufficient_override` — audited, off by default).

The override exists because real low-traffic systems need a path; it is deliberately explicit and rare.

## UI

- "Insufficient evidence: 12 of 100 required events" with the reason.
- A sparkline of counts per window to show whether the trend is improving.
- Never a green badge on an insufficient window.

## Testing

- Exactly at minimum → sufficient.
- Below minimum → `unknown`.
- Missing metric → `unknown` regardless of count.
- Override path audited.

## Dependencies

[metric-calculation](metric-calculation.md).

## Acceptance criteria

- No `pass` or `block` on insufficient windows.
- Override requires permission and reason.
- UI states the numbers, not just "insufficient".

## Related documents

- [guardrail-engine](../08-release-management/guardrail-engine.md)
