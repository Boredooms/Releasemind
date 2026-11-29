# Open Questions

## Purpose

Record decisions that are still open, with options and impact, so they are not forgotten or silently decided.

## Scope

Unresolved product/technical questions.

## Q-01 — FastAPI snippet in the original brief

**Conflict:** the brief included a FastAPI example; the master specification mandates Rust/Axum.
**Resolution:** the Rust backend supersedes it. **Status:** decided (ADR-001). The FastAPI reference is not part of this design; its DTO shape is reflected in `docs/05-api`.

## Q-02 — Router choice (TanStack Router vs React Router)

**Options:** TanStack Router (type-safe routes, file-based, better search param typing) vs React Router (familiar, more material).
**Recommendation:** TanStack Router; React Router acceptable if team familiarity dominates.
**Impact:** route definitions, permission guards, URL state. **Status:** open, non-blocking (M5 decision).

## Q-03 — Supabase pooler mode

**Options:** transaction pooling vs session pooling.
**Decided 2026-11-30:** session pooling (port 5432) for deployed services. Verified on the real project: the transaction pooler intermittently fails sqlx queries with `unnamed prepared statement does not exist` even with the statement cache disabled. **Status:** closed by [ADR-029](../adr/adr-029-render-free-plan-topology.md).

## Q-04 — Audit retention duration

**Spec:** 24 months minimum. **Open:** whether to offer longer retention as a paid option, and whether read-audit (who viewed what) is required by early customers. **Status:** open; 24 months implemented.

## Q-05 — Flagsmith webhooks

**Question:** does Flagsmith expose configuration-change webhooks usable for instant drift detection?
**Status:** unverified; polling (15 min) is the v1 mechanism. If webhooks exist, drift latency improves. **Impact:** drift detection only.

## Q-06 — Flagsmith endpoint shapes

**Status:** documented but not live-verified. Exact paths/fields must be confirmed; adapter isolates them. **Blocker for:** live integration only, not local development.

## Q-07 — Multi-instance orchestrator

**Question:** enable N orchestrator instances with per-release advisory locks?
**Status:** designed, not enabled (1 instance). Requires concurrency and lock-lease testing.

## Q-08 — Frontend token storage

**Status:** decided — Clerk httpOnly cookies; no `localStorage` tokens. Not open; recorded here because it is frequently raised.

## Q-09 — Business metric mapping UI

**Question:** should the mapping (`payment.failed` etc.) be a guided setup step or a settings field?
**Status:** settings field in v1; onboarding prompt is a roadmap item.

## Q-10 — Public status page

**Question:** standalone status page vs in-app status only? **Status:** in-app only in v1.

## Q-11 — Hysteresis and window start
**Question:** the specification defines no hysteresis for automatic advance, and does not say when a stage's first telemetry window opens. **Options:** advance on one pass; require N consecutive passes; time-based dwell. **Recommendation / decision:** N = 2 consecutive passing windows; a block pauses immediately; an unknown resets the streak; the first window opens when the stage is activated (provider read-back matched). **Impact:** auto-advance is at least one window slower. **Owner:** release domain. **Label:** non-blocking. **Status:** Decided — [ADR-021](../adr/adr-021-pass-streak-hysteresis.md).

## Format for new questions

`Q-nn — title` / options / recommendation / impact / status. Close by moving the decision into an ADR or the relevant document and marking it decided with a link.

## Acceptance criteria

- Every open question has an owner and a non-blocking/blocking label.
- Decided questions link to the decision record.

## Related documents

- [architecture-decisions](../02-architecture/architecture-decisions.md)
- [risk-register](risk-register.md)
