# Use Cases

## Purpose

Give implementation-level use cases with preconditions, main flow, alternates, postconditions and owning components.

## Scope

UC-01 … UC-14. Journeys describe user experience; use cases describe system behaviour.

## UC-01 Create release

- **Actor:** release_manager. **Preconditions:** project exists, Flagsmith mapped, ≥1 feature discovered.
- **Main:** validate payload → insert `releases` (`draft`) → insert stages → insert flags → audit + outbox `release.created` → `201`.
- **Alternates:** duplicate name in project → `409 release.duplicate`; invalid stage order → `422 validation.failed`; no feature → `422 release.feature_required`.
- **Postconditions:** release readable, no provider call made.

## UC-02 Analyse release

- **Actor:** release_manager. **Preconditions:** release `draft`, GitHub connected.
- **Main:** set `analyzing` → fetch PR/commit metadata → compute risk with `rules_version` → store summary → `ready` → outbox `release.analysis.completed`.
- **Alternates:** GitHub unreachable → `analysis_degraded` state with `risk_source=manual`, release still `ready`.
- **Postconditions:** risk level and contributing signals persisted.

## UC-03 Start release

- **Main:** validate `ready` → set stage 1 `authorized` (auto for first stage if policy allows) → outbox `rollout.stage.authorized` → orchestrator applies.
- **Alternates:** provider unreachable → stage `failed` after retries, release `paused`; verification mismatch → `verification_failed`.

## UC-04 Advance stage

- **Preconditions:** current stage `active`, latest window complete, decision `PASS`, approval granted if required.
- **Main:** consume approval → set next stage `authorized` → provider write → verify → `active`.
- **Alternates:** approval expired → `409 approval.expired`; decision `UNKNOWN` → `409 release.evidence_insufficient`.

## UC-05 Evaluate guardrails

- **Actor:** system. **Trigger:** window `completed` or manual re-evaluate.
- **Main:** load policy snapshot → compute metrics from window → compare thresholds → persist `release_decisions` with inputs hash → emit event.
- **Postconditions:** decision reproducible from stored inputs.

## UC-06 Request approval

- **Main:** create `approvals` row (`pending`, `expires_at`) → outbox `approval.requested` → email to approvers of the org with permission.
- **Alternates:** no eligible approver → `422 approval.no_approver` and release stays at stage with warning banner.

## UC-07 Approve / reject

- **Main:** validate actor permission, membership, stage state, expiry, self-approval policy → set status → audit → outbox.
- **Concurrency:** `SELECT ... FOR UPDATE` on approval row; second actor gets `409 approval.already_decided`.

## UC-08 Verify provider state

- **Main:** read segment + feature state → compare to desired → run identity probes → persist verification with `probes_passed/total` → emit `flagsmith.state.verified` or `verification.failed`.

## UC-09 Pause release

- **Actors:** system (BLOCK) or release_manager.
- **Main:** set stage `paused`, release `paused`, record reason, notify. **No provider write** — exposure stays as-is until rollback is approved.

## UC-10 Rollback release

- **Main:** create rollback approval if policy requires → on approval, compute target (previous percentage or disabled) → write → verify → release `rolled_back`.
- **Alternates:** verification fails → `rollback_unverified`, incident created, human remediation required.

## UC-11 Kill switch

- **Main:** require `release:kill` + reason → write disabled state at chosen scope → verify → audit `release.kill_switch`.
- **Note:** documented that disabling a flag does not reverse migrations or payments.

## UC-12 Ingest telemetry batch

- **Main:** authenticate API key → validate schema → dedupe by `event_id` → insert → update window counters → `202` with accepted/rejected counts.
- **Alternates:** payload too large → `413`; unknown release → event stored with `unattributed=true`.

## UC-13 Reconcile drift

- **Main:** read provider → compare `observed_state` → insert `integration_drift` → if exposure outside active stage, pause and alert.

## UC-14 Generate autopsy

- **Main:** gather window metrics, decisions, approvals, provider operations, incidents → render report → persist `autopsy_reports` → exportable.

## Dependencies

[user-journeys](user-journeys.md), [release-lifecycle](../08-release-management/release-lifecycle.md).

## Acceptance criteria

- Each use case maps to at least one route and one test.
- Alternates list every error code used.

## Related documents

- [release-state-machine](../08-release-management/release-state-machine.md)
- [api-errors](../05-api/api-errors.md)
