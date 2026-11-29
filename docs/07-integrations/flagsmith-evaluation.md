# Flagsmith Evaluation

## Purpose

Define how ReleaseMind uses Flagsmith evaluation to verify that targeting produces the intended result, without becoming an evaluation engine itself.

## Scope

Identity probes and read-only verification. Application-side SDK usage by customers is out of scope.

## Why evaluate at all

A configuration read proves what the rules *say*; an evaluation proves what the rules *do* for a real identity. ReleaseMind runs both. The evaluation result is the strongest evidence that a rollout percentage actually exposes the feature as intended.

## Mechanism

Two options exist in Flagsmith:

1. **Edge API** — `GET {FLAGSMITH_EDGE_URL}/flags?identifier=<id>` with header `X-Environment-Key: <environment_client_key>`.
2. **Server-side SDK evaluation** — embed the SDK and evaluate locally with a fetched environment document.

ReleaseMind uses the **HTTP edge endpoint** for probes: it is stateless, reflects the currently deployed flags document (subject to provider caching), and keeps the server dependency-light.

> **UNVERIFIED:** exact edge host, query parameter names and caching headers are provider-version specific. Confirm at <https://docs.flagsmith.com> before implementation; the adapter isolates these details.

## Environment key handling

Evaluation requires the **client-side environment key**, which is public by design (it ships in customer apps). ReleaseMind still treats it as sensitive operationally:

- Stored encrypted alongside the management token.
- Never returned by the API (only a suffix for display).
- Sent only to the provider, never to the browser.

## Probe design

| Property | Rule |
| --- | --- |
| Probe identities | 10 per release, generated deterministically from `sha256(release_id || index)` → `rm_probe_<hex>` |
| Stability | Identity strings never change for a release, so results are comparable across stages |
| Distribution | Probes are unopinionated; the test is "expected value matches the segment rule", computed by asking the provider for the split's decision, not by re-implementing hashing |
| Storage | `release_operations.observed_state.probes` = `[{ identity, flag_value }]` (identities are synthetic, safe to store) |
| Frequency | On every apply, on manual verify, and hourly during an active stage |

## Verification logic

ReleaseMind does **not** attempt to predict which probes should be inside the split — that would require re-implementing the provider's hashing. Instead:

1. Read the segment's configured percentage and rules.
2. Evaluate all probes; record each result.
3. Assert consistency conditions:
   - The proportion of probes receiving `true` is within a tolerance band of the configured percentage, given 10 probes: for 10 % expect 0–3 of 10; for 100 % expect 10 of 10; for 1 % expect 0–2 of 10.
   - An identity explicitly in the segment (via a condition the adapter can confirm, e.g. a trait match) must receive `true`.
   - The environment default result for a non-targeted probe matches the configured default (`false` for progressive stages).
4. Record `probes_passed / probes_total` and the expected band.

Band table (10 probes):

| Configured % | Expected true count | Fail if |
| --- | --- | --- |
| 1 | 0–1 | ≥ 4 |
| 5 | 0–2 | ≥ 4 |
| 10 | 0–3 | ≥ 5 |
| 25 | 1–4 | 0 or ≥ 6 |
| 50 | 2–8 | 0 or 10 |
| 100 | 10 | ≤ 9 |

Explicit assertion: **for percentages below 100, the environment default must remain disabled**, otherwise every identity would receive `true` and the band check would fail loudly (which is the desired failure).

## Caching caveat

Provider flag documents are cached at the edge. A probe immediately after a write may return stale values. Mitigation:

1. Verification waits for the provider's advertised cache TTL, or retries the probe up to 3 times over 30 s.
2. The verification record stores the probe timestamps.
3. If results never converge, the stage is marked `verification_failed` and paused.

## Recording

```json
{ "probes": [
    { "identity": "rm_probe_a1b2", "value": true, "checked_at": "2026-11-29T12:04:20Z" },
    { "identity": "rm_probe_c3d4", "value": false, "checked_at": "2026-11-29T12:04:20Z" }
  ],
  "expected_band": [0, 3],
  "true_count": 1,
  "result": "match",
  "environment_default": false }
```

## Failure handling

| Condition | Action |
| --- | --- |
| Edge unreachable | retry, then `verification.inconclusive`; release pauses |
| Band violated | `verification.mismatch`; pause; incident candidate |
| Environment default enabled at < 100 % | immediate mismatch; pause |
| Probe flag missing entirely | `integration.resource_missing` |

## Privacy

Probes are synthetic identifiers. No customer identity is ever evaluated or stored. This is a hard rule: evaluation is for verification, not analytics.

## Dependencies

[flagsmith-management-api](flagsmith-management-api.md).

## Acceptance criteria

- Probe identities are deterministic and synthetic only.
- Band logic unit tested with synthetic provider responses.
- No PII is sent to the provider by ReleaseMind.

## Related documents

- [flagsmith-verification](flagsmith-verification.md)
- [verification scenarios](../11-testing/flagsmith-mock-testing.md)
