# Flagsmith Segments

## Purpose

Explain the segment model ReleaseMind relies on, how targeting is structured, and the rules that prevent accidental broad exposure.

## Scope

Segment semantics and ReleaseMind's usage. Write mechanics in [flagsmith-management-api](flagsmith-management-api.md).

## Provider model (conceptual)

A Flagsmith segment is a named, reusable set of rules. A rule contains conditions (trait/property comparisons) and may include a **percentage split**. Features can have segment overrides, so that users in the segment receive a different value than the environment default.

Precedence, as documented by Flagsmith: identity overrides take precedence over segment overrides, which take precedence over the environment default. Confirm precedence for the deployed version at <https://docs.flagsmith.com>.

> **UNVERIFIED:** whether multiple matching segments resolve by priority/specificity or by any-match with override precedence is version-dependent. ReleaseMind avoids the ambiguity by using **one canary segment per release**.

## ReleaseMind's usage

| Element | Configuration |
| --- | --- |
| Feature | e.g. `release_payment_v2` (boolean) |
| Environment default | disabled |
| Segment | `payment_v2_canary`, conditions include `rm_release` trait or empty conditions with a percentage split |
| Segment override | feature enabled for members |
| Split | the active stage percentage |
| Identity overrides | not used by ReleaseMind (reserved for emergency mitigation by the customer) |

## Why a segment rather than the environment default

1. The default stays disabled, so a misconfiguration cannot expose the feature to everyone.
2. Rolling back is a single split change, not a state flip.
3. Multiple canary segments can coexist for different releases of different features.
4. Kill switch can disable the override while leaving the default untouched.

## The 10 % example

Before approval:

```text
environment default: release_payment_v2 = false
segment payment_v2_canary: split 10 %, conditions []
  override: release_payment_v2 = false
```

After approval:

```text
environment default: release_payment_v2 = false
segment payment_v2_canary: split 10 %, conditions []
  override: release_payment_v2 = true
```

Only identities inside the 10 % split receive `true`. ReleaseMind verifies with probes.

## Segment naming

`<feature_short_name>_canary`, lowercase snake_case, unique per project. Documented in the release; validated on creation (regex `^[a-z][a-z0-9_]{2,60}$`).

## Conditions

ReleaseMind never fabricates conditions. Two supported modes:

| Mode | Config | Behaviour |
| --- | --- | --- |
| Pure percentage | no conditions, split only | any identity may fall inside |
| Trait-gated | condition on a trait the customer sets (e.g. `plan = enterprise`) plus split | exposure requires both |

The mode is chosen at release creation and stored. A trait-gated segment is verified by probing an identity that should match the trait (via an explicit condition check) and one that should not — ReleaseMind confirms the condition text and sends probe identities accordingly.

## Editing by humans

Customers may edit segments in the Flagsmith UI. Consequences:

- A changed split appears as `exposure_changed` drift within one reconciliation cycle.
- Added conditions may reduce exposure below the stage; drift class `cosmetic` only if the split is unchanged and conditions don't affect the probed identities — otherwise `exposure_changed`.
- Deleted segments → `segment_deleted` and the release pauses.

## Segment limits

> **UNVERIFIED:** maximum segments per project and conditions per segment depend on the Flagsmith plan. Confirm at provider pricing/docs. ReleaseMind caps itself at one segment per release to stay well inside any limit.

## Testing

| Test | Expectation |
| --- | --- |
| Split update preserves conditions | fixture with two conditions, split changed, conditions intact |
| Split update preserves other overrides | override list identical except the target |
| Probe inside split | `true` |
| Probe outside split | `false` |
| Environment default disabled | verified separately |

## Dependencies

[flagsmith-integration](flagsmith-integration.md).

## Acceptance criteria

- Exactly one canary segment per release.
- Conditions never modified by ReleaseMind after creation.
- Precedence assumptions documented and verified against the deployed version.

## Related documents

- [flagsmith-rollout](flagsmith-rollout.md)
- [progressive-delivery](../08-release-management/progressive-delivery.md)
