# Approval Workflow

## Purpose

Define how approvals are requested, routed, decided, expired and consumed.

## Scope

Workflow semantics. API in [approval-api](../05-api/approval-api.md); storage in [approvals-schema](../06-database/approvals-schema.md).

## Flow

```mermaid
sequenceDiagram
  participant O as Orchestrator
  participant DB as PostgreSQL
  participant MW as Maintenance
  participant A as Approver
  O->>DB: window PASS, next stage needs approval
  O->>DB: create approval (pending, expires_at)
  O->>MW: outbox approval.requested
  MW->>A: email + in-app badge
  A->>DB: POST approve (reason)
  DB->>O: outbox approval.decided
  O->>O: apply → verify → stage active
  O->>DB: consume approval (consumed_at)
```

## Eligibility

| Rule | Detail |
| --- | --- |
| Who may approve | members with `approval:decide` (`owner`, `admin`, `approver`) |
| Self-approval | forbidden unless `organizations.settings.allow_self_approval = true` |
| Requester | the actor who advanced/requested; recorded as `requested_by` |
| Notification targets | all eligible approvers except the requester (unless self-approval allowed) |
| Minimum approvers | 1 in v1 (`dual_approval` is roadmap) |

## Timing

| Parameter | Default | Bounds |
| --- | --- | --- |
| TTL | 86 400 s (24 h) | 300 s – 604 800 s |
| Expiry sweep | every 60 s by maintenance | — |
| Evidence freshness at decision | decision younger than 2 × window | enforced |
| Grace after expiry | none | — |

## Decision requirements

- A reason string ≥ 10 characters is mandatory for both approve and reject.
- Approval and rejection are terminal for that approval object.
- A rejected stage returns the release to `running` at the current exposure; the operator may request a new approval later (after new evidence).

## Consumption

`consumed_at` marks the approval as used by a transition. Rules:

1. Consumption happens in the same transaction that authorizes the stage.
2. An approval can be consumed exactly once (`consumed_at IS NULL` check under row lock).
3. If the transition later fails during provider application, the approval remains **consumed** — the failure is about the provider, not the authorisation. A retry of the application uses the same authorisation (recorded by `operation_key`); a *new* advance requires a new approval.

## Expiry

- Sweep sets `status = expired` where `expires_at < now()` and `status = pending`.
- Expired approvals cannot be approved (`409 approval.expired`).
- The UI shows the remaining time and colours it warning < 4 h, danger < 1 h.
- Expiry emits `approval.expired`, which the UI uses to remove the item from the queue.

## Escalation and gaps

| Situation | Behaviour |
| --- | --- |
| No eligible approver | approval creation fails with `422 approval.no_approver`; release stays at stage with a warning |
| Approver unavailable | TTL expires; a new request is created after fresh evidence |
| Multiple pending for one stage | impossible (partial unique index) |
| Org has one owner who is also the requester | self-approval rule blocks; admin must enable the setting or add an approver |

## Audit

| Event | Recorded |
| --- | --- |
| `approval.requested` | requester, stage, from/to %, expiry, evidence id |
| `approval.approved` | actor, role used, reason, timestamp |
| `approval.rejected` | actor, reason |
| `approval.expired` | system |
| `approval.consumed` | transition id |

## Notifications

Email (Resend) + in-app badge. Failed email is visible on the approval detail ("Notification failed — resend"), and the approval remains actionable.

## Anti-patterns

| Banned | Reason |
| --- | --- |
| Approving without seeing the target percentage | blind authorisation |
| Reusing an approval for a different stage | scope violation |
| Auto-approving when policy requires human approval | policy breach |
| Extending an approval TTL | creates indefinite authorisation |

## Testing

| Test | Expectation |
| --- | --- |
| Approve as requester | 403 |
| Approve after expiry | 409 |
| Two approvers concurrently | one 200, one 409 |
| Reject then re-request | new approval, old terminal |
| Approve without reason | 422 |
| Approval consumed twice | second transition blocked |

## Dependencies

[release-state-machine](release-state-machine.md).

## Acceptance criteria

- No transition to `authorized` without a valid approval when required.
- Every decision has an actor and a reason.
- Expiry sweep runs reliably (heartbeat monitored).

## Related documents

- [rollback-policy](rollback-policy.md)
- [approvals-schema](../06-database/approvals-schema.md)
