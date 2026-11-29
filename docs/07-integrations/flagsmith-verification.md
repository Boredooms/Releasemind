# Flagsmith Verification

## Purpose

Define the read-back verification that makes "applied" trustworthy.

## Scope

Verification after any provider write. Probes in [flagsmith-evaluation](flagsmith-evaluation.md).

## Principle

A write response is intent, not fact. ReleaseMind records `applied` only when an independent read shows the desired state and probe evaluation is consistent.

## Checks

| # | Check | Comparison |
| --- | --- | --- |
| V1 | Segment id | observed == desired |
| V2 | Percentage split | observed == desired |
| V3 | Feature override for the segment | observed enabled == desired |
| V4 | Existing conditions preserved | observed conditions == pre-write snapshot |
| V5 | Environment default | unchanged (unless promotion policy) |
| V6 | Probe results | within expected band; no out-of-band `true` at < 100 % |

All six required. A partial pass is a failure.

## Mapping differences

| Field | Normalisation before compare |
| --- | --- |
| Percentage | integer; provider may return `"10.0"` → parse to int |
| Booleans | explicit `true/false`; strings `"true"` normalised |
| Conditions | order-insensitive comparison of a canonical structure |
| Overrides | keyed by feature, order-insensitive |
| IDs | numeric vs string normalised to string |

Canonicalisation is a pure function with unit tests; it is the only place provider quirks are handled.

## Result states

| Result | Meaning | Effect |
| --- | --- | --- |
| `match` | all checks pass | stage `active` |
| `mismatch` | a field differs | retry apply ≤ 3, then `failed` + pause + incident |
| `inconclusive` | probes could not run (edge unavailable) | stage stays `applying`, retry up to 60 s, then `verification_failed` |
| `skipped` | no write attempted (pre-verified already at desired) | recorded as `no_op` with `verified_at` set from the pre-read |

## Timing

| Step | Timeout | Retry |
| --- | --- | --- |
| Read-back | 10 s | 2 |
| Probes | 10 s | 3 over 30 s (cache) |
| Total verification budget | 45 s | — |

If the budget is exhausted, the stage becomes `verification_failed` and the release pauses. This is intentionally conservative: a stuck verification is worse than a paused release.

## Record

```json
{ "operation_id": "…", "release_id": "…", "stage_id": "…",
  "desired": { "segment_id": "812", "percentage": 10, "feature_enabled": true },
  "observed": { "segment_id": "812", "percentage": 10, "feature_enabled": true },
  "checks": { "segment_id": true, "percentage": true, "feature_enabled": true,
              "conditions_preserved": true, "environment_default_unchanged": true, "probes_in_band": true },
  "probes": { "total": 10, "true_count": 1, "band": [0, 3] },
  "result": "match", "verified_at": "2026-11-29T12:04:31Z",
  "duration_ms": 1840 }
```

Stored on `release_operations.observed_state` and surfaced by the API.

## Live verification log

Verified: 2026-11-29 against `https://api.flagsmith.com/api/v1` (project `ReleaseMind`, Development environment) using an organisation API key. These results supersede the draft shapes in [flagsmith-management-api](flagsmith-management-api.md).

| Operation | Result |
| --- | --- |
| Authentication | `Authorization: Api-Key <organisation key>` returns 200. `Token <key>` is the header for user tokens and also returns 200 for that token type. |
| `GET /projects/` | bare JSON array |
| `GET /environments/?project={id}` | paged object `{count,next,previous,results}`; each environment has `id` and `api_key` |
| `GET /projects/{id}/features/`, `/segments/` | paged objects |
| `POST /projects/{id}/features/` | 201; body `{name, description, default_enabled, initial_value, type}` |
| `POST /projects/{id}/segments/` | 201; a `PERCENTAGE_SPLIT` condition requires `property: null` (an empty string is rejected with 400) and `value` as a string, for example `"1"` |
| `POST /features/feature-segments/` | 201; body `{feature, segment, environment, priority}` |
| `POST /features/featurestates/` | 400 `This environment uses v2 feature versioning`. Segment overrides are created through `POST /environments/{id}/features/{feature}/versions/`, then `POST .../versions/{uuid}/featurestates/` with `feature_segment: {segment, priority}`, then `POST .../versions/{uuid}/publish/`. All three returned 2xx. |
| `PATCH /projects/{id}/segments/{segment}/` with `{"rules": <rules read immediately before>}` | 200. Rule and condition ids stay stable and only the split value changes. A separate read confirmed the new value. |

The `integrations` crate implements exactly these operations. `cargo test -p releasemind-integrations --test live_flagsmith -- --ignored` performs a real write of 1 to 5 to 1 with a verification read after each write.
## Drift versus mismatch

| Situation | Classification |
| --- | --- |
| Write succeeded, read-back differs within seconds | `mismatch` (verification failure) |
| Read-back matched, later reconciliation differs | `drift` |
| Someone edited in the provider UI mid-apply | `mismatch` + drift record |

Both pause the release; the distinction matters for the UI wording and the incident trigger.

## Manual verification

`POST /releases/{id}/verify-flags` re-runs the checks without a write. Rate limited to 6/min. Useful after a manual provider fix during an incident.

## UI contract

- Green "Verified at HH:MM:SS" only when `result = match`.
- Amber "Verifying…" during the budget.
- Red "Verification failed" with the failing checks and a diff.
- Never show "Applied" without a verification timestamp.

## Testing

| Test | Expectation |
| --- | --- |
| Provider returns stale read then fresh | match after retry |
| Percentage differs | mismatch after 3 attempts → paused |
| Condition dropped by a buggy PUT | mismatch on V4 |
| Edge down | inconclusive → paused after 60 s |
| Pre-verified path | no write, `no_op` with verified_at |

## Dependencies

[flagsmith-rollout](flagsmith-rollout.md).

## Acceptance criteria

- No unit test or fixture can set `status=applied` without `verified_at` (DB CHECK).
- All six checks implemented and individually tested.
- UI never displays success without verification.

## Related documents

- [flagsmith-drift-detection](flagsmith-drift-detection.md)
- [release-recovery](../08-release-management/release-recovery.md)
