# Functional Requirements

## Purpose

Specify each functional requirement precisely enough to implement and test: behaviour, inputs, outputs, failures and owning service.

## Scope

`FR-01` to `FR-35`. Non-functional constraints are in [non-functional-requirements](non-functional-requirements.md).

## FR-01 — Authentication

- Every `/api/v1/*` route except `/health/*` requires `Authorization: Bearer <clerk-jwt>`.
- Verification: fetch JWKS (cached 12 h, refreshed on `kid` miss), validate `iss`, `azp`, `exp`, `nbf`, signature algorithm RS256.
- Failure: `401` with code `auth.invalid_token`, `auth.token_expired` or `auth.jwks_unavailable`.
- Owner: all services via `crates/auth`.

## FR-02 — Organisation provisioning

- On first authenticated request with an unknown `sub`, create `users` row.
- Creating an organisation sets the creator as `owner` in `memberships`.
- Clerk organisation id (if present) stored in `organizations.clerk_organization_id` (nullable, unique).
- Owner can invite members by email; invitation stored in `membership_invitations` with token hash, 7-day expiry.
- Owner/admin can change a role; the last owner cannot be demoted (`409 org.last_owner`).

## FR-03 — Projects

- `POST /api/v1/projects` requires `project:create`; sets `organization_id` from the caller's membership, never from the body.
- Fields: `name` (2–80 chars), `slug` (unique per org, `^[a-z0-9-]{2,40}$`), `description` (≤ 500), `repository_full_name` (optional until GitHub connected).
- Delete is soft (`deleted_at`), cascading visibility removal, data retained per [data-retention](../06-database/data-retention.md).

## FR-04 — Integrations

- Two provider types in v1: `flagsmith`, `github`.
- Connection stores reference plus **encrypted** credential (`credential_ciphertext`, `credential_key_version`) — never plaintext.
- On connect, the service performs a provider validation call and stores `status = connected | invalid_credentials | unreachable`.
- `DELETE /api/v1/integrations/{id}` revokes locally and, for GitHub, records that the installation must be removed by the user.

## FR-05 — Release creation

- Requires: project, name, environment mapping, at least one Flagsmith feature, at least one stage, policy (default from project or org).
- Release is created in `draft`; `POST /analyze` moves it to `analyzing` then `ready`.
- Every stage row is created up front (percentages ascending, last = 100, max 8 stages), preserving ordering by `position`.

## FR-06 — GitHub change ingestion

- `POST /webhooks/github` verifies `X-Hub-Signature-256` HMAC-SHA256 with the app webhook secret, constant-time compare.
- Supported events: `pull_request`, `push`, `installation`, `workflow_run`.
- Deduplicate on `X-GitHub-Delivery`; duplicates return `200` with `{ "status": "duplicate" }` and produce no new rows.
- Store `release_changes` rows referencing `pr_number`, `commit_sha`, `files_changed`, `additions`, `deletions`.

## FR-07 — Change-risk scoring

Deterministic, versioned rules (see [release-risk-analysis](../08-release-management/release-risk-analysis.md)):

| Signal | Weight | Source |
| --- | --- | --- |
| Payment/billing path touched | 30 | path globs |
| Auth/security path touched | 25 | path globs |
| Migration file added | 30 | path globs |
| > 20 files changed | 10 | file count |
| No test files in diff | 10 | file count |
| Docs only | −20 | path globs |

Score clamps to 0–100; mapping: `<25 low`, `25–49 medium`, `50–74 high`, `≥75 critical`. Stored with `rules_version`.

## FR-08 — Rollout stages

- Percentages integer 1..100, strictly ascending, unique per release, terminal stage exactly 100.
- Each stage may override guardrail thresholds; unset values inherit from the release policy.
- Editing stages is allowed only in `draft`/`ready`.

## FR-09 — State machine enforcement

- All transitions go through `release_state_machine` in `crates/domain`; illegal transitions return `409 release.invalid_transition`.
- Transition is applied inside a transaction that also writes the audit row and the outbox event.

## FR-10 — Stage proposal and approval

- When a stage becomes eligible (previous stage `active` + decision `PASS` + window complete), the orchestrator creates a `stage_proposal` and, if policy requires approval, an `approvals` row with `expires_at`.
- `auto_advance` is false by default and MUST be false when any guardrail is configured as protected.

## FR-11 — Flagsmith segment percentage update

- Compute desired segment rule: preserve existing conditions, set percentage split to stage value, keep feature override.
- Call Management API update, capture request id, response status, and body hash.
- Never mutate environment-level default for progressive stages.

## FR-12 — Idempotency

- Every mutating endpoint accepts `Idempotency-Key`; stored in `idempotency_keys` with request hash and response snapshot (24 h).
- Provider writes use a deterministic `operation_key = hash(release_id, stage_id, desired_state, attempt_epoch)`; a repeated key within the attempt window does not re-issue the write.

## FR-13 — Outbox

- State change, audit row and outbox row commit atomically.
- Relay claims rows with `FOR UPDATE SKIP LOCKED`, publishes to consumers (in-process channel or HTTP), marks `dispatched_at`.
- Delivery is at-least-once; consumers dedupe by `event_id`.

## FR-14/15 — Desired/observed state and verification

- After the write, release-orchestrator re-reads the segment and feature state.
- Match compares `percentage`, `feature_enabled_for_segment`, `segment_id`, `environment_id`.
- Mismatch → retry up to 3 with backoff → then `verification_failed`, stage `failed`, release `paused`, incident candidate created.

## FR-16 — Drift detection

Every 15 minutes the maintenance worker reconciles active releases: read provider state, compare with `observed_state`. Differences create `integration_drift` rows and, if exposure moved outside the active stage, emit `drift.detected` and pause.

## FR-17 — Identity evaluation

Probe a set of deterministic identifiers (stored `evaluation_probes`, 10 per release) via the Flagsmith evaluation endpoint. Expect: identifiers inside the split evaluate `true`, outside `false`, environment default unchanged. Results stored on the verification record.

## FR-18/19 — Approvals

- Approval fields: `release_id`, `stage_id`, `requested_by`, `target_percentage`, `expires_at` (default 24 h), `status`, `decided_by`, `decided_at`, `reason`.
- Single-use: consumption writes `consumed_at`; reuse returns `409 approval.already_consumed`.
- Expired approval cannot authorise; request must be re-issued after fresh telemetry.

## FR-20/21 — Rollback and kill switch

- Rollback executes the configured rollback mode: `revert_to_previous_percentage` (default) or `disable_feature`; both require approval unless policy says `rollback_requires_approval = false`.
- Kill switch disables the feature's segment override and, if `kill_scope = environment`, the environment state; requires `release:kill` permission and a reason string.

## FR-22 to FR-25 — Telemetry and guardrails

See [telemetry-ingestion](../09-observability/telemetry-ingestion.md), [metric-calculation](../09-observability/metric-calculation.md) and [guardrail-engine](../08-release-management/guardrail-engine.md).

## FR-26 — Automatic pause

On `BLOCK`, the orchestrator sets the stage to `paused`, the release to `paused`, records the decision, emits `rollout.paused` and notifies approvers. No provider write occurs.

## FR-27 — Email

Resend sends: approval requested, approval decided, release paused, release completed, incident opened. Templates versioned in `crates/application/src/notify/templates`.

## FR-28/29 — API keys and rate limits

- Project-scoped telemetry keys (`rm_tel_` prefix) stored as SHA-256 hash + prefix for display.
- Limits: 600 rpm per API key (burst 1200), 120 rpm per user for management writes; exceeding returns `429` with `Retry-After`.

## FR-30/31 — Timeline and audit

- Timeline merges audit rows, decisions, approvals and provider operations chronologically with a stable cursor.
- Audit rows are append-only (`REVOKE UPDATE, DELETE`), include `actor_type`, `actor_id`, `action`, `subject_type`, `subject_id`, `before`, `after`, `correlation_id`, `occurred_at`.

## FR-32 to FR-35

Release Memory similarity (cosine over structured feature vector), experiment comparison, incident/autopsy records, and `/health/live` + `/health/ready` are specified in their dedicated documents.

## Dependencies

[product-requirements](product-requirements.md).

## Acceptance criteria

- Each requirement has an implementation surface and a test in [testing-strategy](../11-testing/testing-strategy.md).
- No endpoint in [05-api](../05-api/api-overview.md) implements behaviour absent here.

## Related documents

- [non-functional-requirements](non-functional-requirements.md)
- [release-state-machine](../08-release-management/release-state-machine.md)
- [acceptance-criteria](acceptance-criteria.md)
