# Flagsmith Rollout

## Purpose

Describe exactly what changes in Flagsmith at each rollout stage, and what must not change.

## Scope

Provider-side mechanics of progressive delivery. Domain policy in [rollout-policy](../08-release-management/rollout-policy.md).

## The rule

**Advancing a stage changes exactly one value: the canary segment's percentage split.**

Everything else — feature key, segment identity, conditions, overrides, environment default — stays byte-identical. Any other difference is a defect.

## Stage write sequence

```mermaid
sequenceDiagram
  participant O as Orchestrator
  participant DB as PostgreSQL
  participant FS as Flagsmith
  O->>DB: begin; insert operation (in_flight, desired)
  O->>DB: commit
  O->>FS: GET segment (pre-read)
  FS-->>O: current rules
  O->>FS: PUT segment (split = stage %)
  FS-->>O: 2xx
  O->>FS: GET segment (read-back)
  FS-->>O: observed
  O->>FS: evaluate probes
  FS-->>O: values
  O->>DB: operation applied + verified_at; stage active; audit; outbox
```

The operation row is committed **before** the external call so a crash leaves a record to reconcile against.

## Percentage ladder

Canonical demo ladder: 1 → 5 → 10 → 25 → 50 → 100.

| Stage | Split | Expected probe result (10 probes) | Environment default |
| --- | --- | --- | --- |
| 1 % | 1 | 0–1 true | disabled |
| 5 % | 5 | 0–2 true | disabled |
| 10 % | 10 | 0–3 true | disabled |
| 25 % | 25 | 1–4 true | disabled |
| 50 % | 50 | 2–8 true | disabled |
| 100 % | 100 | 10 true | disabled, unless `promote_to_environment_default` |

## Terminal stage (100 %)

Two modes, chosen by policy:

| Mode | Behaviour | Risk |
| --- | --- | --- |
| `segment_only` (default) | split = 100 %, environment default remains disabled | a later segment edit still affects exposure; rollback is trivial |
| `promote_to_environment_default` | split = 100 %, environment default enabled, segment override removed | rollback requires re-creating the override; only for teams that want the flag to be the permanent control |

ReleaseMind defaults to `segment_only` and documents the choice at release creation.

## Rollback writes

| Rollback mode | Provider change |
| --- | --- |
| `previous_percentage` | split ← previous stage percentage |
| `disable_feature` | segment override `enabled = false` (split unchanged) |

Neither touches the environment default. Both are verified by read-back plus probes.

## Kill switch

| Scope | Write |
| --- | --- |
| `segment` (default) | segment override disabled |
| `environment` | feature state disabled in the environment (affects all users) |

The environment variant requires `release:kill` and an explicit confirmation because it changes behaviour for users outside the canary.

## What must never happen

1. Setting the environment default to enabled to represent "10 %".
2. Changing segment conditions during a rollout.
3. Adding or removing identity overrides.
4. Writing to a different environment than the one mapped.
5. Marking a stage applied without read-back.
6. Applying two stages concurrently.

## Provider caching

Flagsmith edge evaluation caches the flag document. Verification therefore retries probes for up to 30 s before declaring a mismatch. The stage status stays `applying` during this window, and the UI shows "Verifying".

## Rate and quota awareness

> **UNVERIFIED:** management API quotas by plan. ReleaseMind limits itself to 8 concurrent calls and 30 writes/minute per organisation, well below typical documented limits; confirm at <https://www.flagsmith.com/pricing>.

## Observability

Per stage: span `flagsmith.apply_segment_split` with `from`, `to`, `segment_id`, `result`; metrics `provider_write_duration_seconds`, `provider_write_total{result}`.

## Dependencies

[flagsmith-management-api](flagsmith-management-api.md), [flagsmith-verification](flagsmith-verification.md).

## Acceptance criteria

- Snapshot test asserts the update body differs from the pre-read only in the split value.
- No path writes the environment default during a progressive stage.
- 100 % segment-only mode verified in staging.

## Related documents

- [progressive-delivery](../08-release-management/progressive-delivery.md)
- [rollback-policy](../08-release-management/rollback-policy.md)
