# Rollout Policy

## Purpose

Define the rules that decide when a stage may advance, pause or end, independent of implementation.

## Scope

Policy semantics. State transitions in [release-state-machine](release-state-machine.md); stage configuration in [progressive-delivery](progressive-delivery.md).

## Policy inputs

| Input | Source |
| --- | --- |
| Stage percentage | `rollout_stages.percentage` |
| Window length | stage override or release `window_seconds` |
| Thresholds | policy snapshot + stage overrides |
| Minimum samples | policy snapshot |
| Approval requirement | stage `requires_approval` and policy |
| Latest decision | `release_decisions` |
| Verification state | `release_operations.verified_at` |
| Open drift | `integration_drift` unresolved |

## Advancement predicate

A stage may advance **iff all** are true:

1. Current stage status is `active`.
2. The stage's monitoring window has closed (`window_closes_at <= now()`).
3. A decision exists for that window with `result = pass`.
4. That decision's `sufficient = true`.
5. The decision is not stale (younger than 2 × window length at decision time).
6. No unresolved `exposure_changed`/`feature_disabled`/`segment_deleted` drift.
7. The latest verification for the current stage is `match`.
8. Approval exists and is valid, if required.
9. Release status is `running` (not paused, not rolling back).

If any fails, the advance is refused with a code identifying the first failing predicate.

## Pause predicate

Pause (without changing exposure) when any is true:

1. Decision `result = block`.
2. Verification failed after retries.
3. Drift classified as exposure-affecting.
4. Operator requests pause.
5. (Optional) Telemetry missing for 3 consecutive windows → `unknown` streak triggers a warning, and pause if `pause_on_missing_telemetry = true` (default false).

`unknown` alone never pauses by default; it blocks advancement.

## Completion predicate

Release completes iff the terminal stage is `active` and verified. A terminal stage without a decision window still requires verification (100 % is a configuration state, not a health claim).

## Approval policy

| Setting | Effect |
| --- | --- |
| `approval_required_for_every_stage = true` (default) | every stage after the first needs approval |
| `false` + `auto_advance = false` | stages advance on PASS without approval (manual trigger) |
| `false` + `auto_advance = true` | automatic advance on PASS (documented risk; forbidden on protected checks) |
| Stage `requires_approval = false` | per-stage exemption for low-risk stages (e.g. 1 % → 5 %) |

Approval TTL must exceed a typical on-call response time; default 24 h.

## Sample sufficiency policy

`minimum_sample_count` applies per window. For low-traffic features:

- Prefer longer windows over lowering the minimum.
- A stage may be configured with `minimum_sample_count = 50` but the UI warns below 100.
- Repeated `unknown` windows (≥ 3) surface an actionable banner: extend the window or increase traffic.

## Risk-weighted policy

Release `risk_level` may raise requirements (never lower them):

| Risk | Additional requirement |
| --- | --- |
| `low` | none |
| `medium` | approval on every stage (forced) |
| `high` | approval + minimum window 10 min |
| `critical` | approval by a second approver if `dual_approval = true` (roadmap) |

Risk-based tightening is applied when the policy snapshot is created, so it cannot be waived mid-release.

## Configuration examples

**Conservative (default)**

| Setting | Value |
| --- | --- |
| stages | 1, 5, 10, 25, 50, 100 |
| window | 300 s |
| approval | every stage |
| auto_advance | false |
| rollback | approval required |

**Fast (internal tools)**

| Setting | Value |
| --- | --- |
| stages | 10, 50, 100 |
| window | 120 s |
| minimum samples | 50 |
| approval | first and last only |
| auto_advance | false |

## What policy must never allow

1. Advancing without a `pass` decision.
2. Skipping the terminal 100 % stage.
3. Lowering thresholds after a decision exists.
4. Approval reuse across stages.
5. Auto-advance when a guardrail is failing.

## Dependencies

[guardrail-engine](guardrail-engine.md).

## Acceptance criteria

- Advancement predicate implemented as a single function with a test per predicate.
- Every refusal returns an identifiable reason.
- Policy changes audited with before/after.

## Related documents

- [progressive-delivery](progressive-delivery.md)
- [release-policies-schema](../06-database/release-policies-schema.md)
