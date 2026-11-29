# Progressive Delivery

## Purpose

Explain what ReleaseMind means by progressive delivery and precisely how exposure increases.

## Scope

Delivery model. Provider mechanics in [flagsmith-rollout](../07-integrations/flagsmith-rollout.md).

## Definition

Progressive delivery in ReleaseMind = **feature-flag exposure increased in ordered stages, each gated by evidence and (by default) human approval**.

It is explicitly **not** traffic splitting, load-balancer weighting or blue/green deployment. ReleaseMind controls who *sees* a feature, not which servers serve the request. This distinction is stated in the UI ("exposure", not "traffic").

## The ladder

| Stage | Exposure | Typical duration | Evidence required |
| --- | --- | --- | --- |
| 1 | 1 % | 5–30 min | window + PASS |
| 2 | 5 % | 10–30 min | window + PASS + approval |
| 3 | 10 % | 30–60 min | window + PASS + approval |
| 4 | 25 % | 1–2 h | window + PASS + approval |
| 5 | 50 % | 2–24 h | window + PASS + approval |
| 6 | 100 % | — | window + PASS + approval |

Durations are conventions, not enforced; the window length is.

## Exposure semantics

> 10 % means approximately 10 % of **identities** that match the segment's conditions receive the feature, determined deterministically by the provider. The same identity always gets the same answer for a given split.

Consequences:

- Exposure is not a request percentage.
- A user in the canary keeps the feature as exposure grows (sticky assignment within a split change is provider-dependent — verify per version).
- Changing the split may move users in or out; this is expected and is why verification uses bands rather than exact sets.

## Control and treatment

| Cohort | Definition |
| --- | --- |
| Treatment | identities inside the canary segment (receive the feature) |
| Control | identities outside the segment but attributed to the release window (receive the old path) |

Control data only exists if the customer's application sends events with `variant=control`. If it does not, ReleaseMind reports treatment-only metrics and says so explicitly. It never fabricates a control cohort.

## Stage completion

A stage "completes" when:

1. Its window closes,
2. a decision is recorded,
3. and the release either advances (next stage authorized) or pauses.

A stage stays `active` indefinitely if the operator does not advance — that is a valid, safe state.

## Monitoring window

| Property | Rule |
| --- | --- |
| Length | per stage, default 300 s; minimum 60 s |
| Start | when the stage becomes `active` (post-verification) |
| Extension | allowed via API, audited; max 3 extensions |
| Alignment | windows are contiguous from stage start, not wall-clock aligned |

## Anti-patterns

| Banned | Reason |
| --- | --- |
| Jumping from 1 % to 100 % | defeats the purpose |
| Advancing without a closed window | no evidence |
| Treating "no errors reported" as pass | telemetry absence is `unknown` |
| Multiple concurrent stages | impossible by schema |
| Using environment-default flips as stages | loses rollback precision |

## When progressive delivery is inappropriate

- Irreversible migrations (exposure control cannot undo schema changes).
- Changes that alter shared state on first execution (payments, emails, deletes) — the flag must gate the *read path* or be paired with idempotent writes.
- Purely cosmetic changes where telemetry cannot measure effect — still allowed, but the policy should use coarse stages and explicit human approval.

These are surfaced as advisory notes when creating a release whose changed paths match a configured risky-path list.

## Metrics that matter per stage

| Metric | Why |
| --- | --- |
| Error rate | general health |
| Business failure rate (e.g. payment failure) | domain health |
| P95 latency | user-visible regression |
| Sample count | sufficiency |
| Exposure ratio (treatment vs control) | confirms the split is applied |

## Dependencies

[rollout-policy](rollout-policy.md).

## Acceptance criteria

- UI consistently uses "exposure", never "traffic".
- Control metrics only appear when control events exist.
- Window extension audited.

## Related documents

- [flagsmith-rollout](../07-integrations/flagsmith-rollout.md)
- [rollout-stages-schema](../06-database/rollout-stages-schema.md)
