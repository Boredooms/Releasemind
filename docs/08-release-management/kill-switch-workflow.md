# Kill Switch Workflow

## Purpose

Define the emergency exposure-removal path that is faster than rollback but still accountable.

## Scope

Kill switch semantics. Rollback in [rollback-policy](rollback-policy.md).

## Difference from rollback

| | Kill switch | Rollback |
| --- | --- | --- |
| Speed | immediate (no approval by default) | approval per policy |
| Scope | disable exposure now | return to a previous stage |
| Requires reason | yes (≥ 10 chars) | yes |
| Reversible | yes, by re-enabling | yes, by advancing again |
| Use case | active incident, unknown severity | controlled retreat with approval |

## Permission and guard

- Requires `release:kill` (`owner`, `admin`, `approver`).
- Requires a reason string ≥ 10 characters.
- Requires typed confirmation in the UI (feature key).
- Subject to rate limiting: 5 per minute per organisation.
- Audited as `release.kill_switch`.

There is deliberately **no approval step**: an approver is by definition authorised, and requiring a second person during an incident costs minutes.

## Scope options

| Scope | Write | Blast radius |
| --- | --- | --- |
| `segment` (default) | segment override disabled | canary identities only |
| `environment` | feature state disabled in environment | all users of that feature |

`environment` requires an additional confirmation and is recorded with `scope` in the audit row. It is the correct choice when the segment itself may be misconfigured.

## Execution

```text
1. validate permission + reason
2. insert release_operations (operation_type=kill_switch, desired=disabled)
3. update release (kill_switch_active=true), stages paused
4. commit + outbox release.kill_switch
5. orchestrator writes provider state
6. verify read-back + probes (all false / expected)
7. audit + notify admins
```

Steps 1–4 return quickly (`202`); the write happens asynchronously. The UI shows "Kill switch requested — applying" then "Disabled — verified".

## Effect on the release

| Field | Change |
| --- | --- |
| `releases.kill_switch_active` | true |
| `releases.status` | `paused` |
| `rollout_stages.status` | `paused` |
| open approvals | `cancelled` |
| incident | created if none exists (`trigger = manual`) |

## Re-enabling

Re-enabling is **not** a kill-switch action. It requires:

1. A new approval (kind `stage_advance`) with evidence, or
2. A new release.

This prevents a reflexive "turn it back on" during an unresolved incident. The UI offers "Create recovery release" from the paused state.

## Failure

| Failure | Handling |
| --- | --- |
| Write fails | retries; if all fail, alert with "kill switch FAILED — disable manually in Flagsmith" and a deep link |
| Verification mismatch | same alert; the release stays `paused` with `kill_switch_active = true` so state is unambiguous |
| Provider unreachable | alert immediately after retries (this is a high-severity condition) |

The manual fallback is explicit because a failed kill switch during an incident is worse than a failed rollout.

## Audit content

```json
{ "action": "release.kill_switch",
  "before": { "feature_enabled_for_segment": true, "scope": "segment" },
  "after": { "feature_enabled_for_segment": false, "scope": "segment" },
  "actor": { "type": "user", "id": "user_…", "label": "daniel@payflow.dev" },
  "result": "success" }
```

## Testing

| Test | Expectation |
| --- | --- |
| Approver triggers kill switch | provider disabled, verified, release paused |
| Developer attempts | 403 |
| Missing reason | 422 |
| Environment scope | environment state disabled, all probes false |
| Provider down | alert emitted, release `paused` with `kill_switch_active` true |
| Open approvals cancelled | statuses updated |

## Dependencies

[flagsmith-rollout](../07-integrations/flagsmith-rollout.md).

## Acceptance criteria

- Time from request to verified disable measured (< 60 s typical).
- Manual fallback documented in the UI on failure.
- No path re-enables without approval.

## Related documents

- [rollback-policy](rollback-policy.md)
- [incident-response](../09-observability/incident-response.md)
