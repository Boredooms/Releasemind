# Release Risk Analysis

## Purpose

Define the deterministic, transparent risk score computed from a code change.

## Scope

Risk scoring only. AI-assisted narrative (roadmap) in [ADR-020](../adr/adr-020-ai-analysis-boundaries.md).

## Principles

1. **Deterministic.** Same inputs + rules version → same score.
2. **Transparent.** Every contributing signal is shown with its weight.
3. **Versioned.** `rules_version` stored with the score.
4. **Advisory for policy, not authoritative.** Risk can tighten requirements; it never bypasses guardrails or approvals.

## Signals (rules version 1)

| Signal | Weight | Detection |
| --- | --- | --- |
| Payment/billing path touched | +30 | changed path matches `**/payment*/**`, `**/billing/**`, `**/checkout/**` |
| Auth/security path touched | +25 | `**/auth/**`, `**/security/**`, `**/*token*` |
| Migration added | +30 | path matches `migrations/**` or `**/*.sql` under a migrations dir |
| Large diff | +10 | `files_changed > 20` |
| No tests in diff | +10 | no path matching `**/*test*`, `**/tests/**`, `**/__tests__/**` |
| Documentation only | −20 | all paths match `**/*.md`, `docs/**` |
| Config/infra change | +10 | `**/Dockerfile`, `**/*.yaml` under infra, `**/.env*` |
| Dependency manifest change | +15 | `package.json`, `Cargo.toml`, `requirements.txt` |

Score clamps to 0–100.

## Mapping

| Score | Risk | Policy effect |
| --- | --- | --- |
| 0–24 | low | none |
| 25–49 | medium | approval forced on every stage |
| 50–74 | high | approval + minimum window 600 s |
| 75–100 | critical | high + admin approval recommended (warning in UI) |

## Computation

```text
signals = []
for rule in rules:
    if rule.matches(changed_paths, stats): signals.push(rule)

score = clamp(sum(weights), 0, 100)
```

Rules live in configuration (`rules/v1.toml`) so they can be tuned without code changes, but the version must be bumped when weights change, and historical scores keep their version.

## Inputs

| Input | Source | Fallback |
| --- | --- | --- |
| `changed_paths` | GitHub PR files API (≤ 500) | null → only stat-based rules apply |
| `files_changed`, `additions`, `deletions` | PR payload | — |
| Linked PR / commit | release_changes | manual release → `risk_source = manual` |

## Degraded mode

If GitHub enrichment fails:

- `risk_level = medium` default,
- `risk_source = manual`,
- `risk_signals = [{ "signal": "analysis_unavailable", "weight": 0 }]`,
- the UI shows "Risk could not be computed — GitHub unavailable. Default applied."

Never silently claim `low`.

## Display

Risk panel shows: level, score, each signal with weight and matched evidence (e.g. the matched paths), rules version, and the policy consequences. No AI text in v1.

## Extensions (roadmap)

- Historical outcome weighting from Release Memory (e.g. +10 if the same paths caused an incident in the last 90 days).
- Per-org custom rules.
- AI narrative explaining the diff (never modifying the score).

## Testing

| Test | Expectation |
| --- | --- |
| Payment path only | score 30, medium |
| Payment + migration + no tests | 70, high |
| Docs only | 0 (clamped), low |
| > 20 files, tests present | 10, low |
| Missing paths | medium via degraded mode |
| Same inputs twice | identical output |

## Dependencies

[github-webhooks](../07-integrations/github-webhooks.md).

## Acceptance criteria

- Score reproducible with the stored rules version.
- Every signal shown in the UI.
- Degraded mode never yields `low`.

## Related documents

- [telemetry-evaluation](telemetry-evaluation.md)
- [ADR-020](../adr/adr-020-ai-analysis-boundaries.md)
