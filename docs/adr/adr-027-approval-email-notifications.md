# ADR-027: Approval emails through Resend, with organisation-level extra recipients
## Status
Accepted — 2026-11-29.
## Context
[approval-workflow](../08-release-management/approval-workflow.md) says approval requests notify all eligible approvers except the requester (unless self-approval is allowed). A small organisation often has one member, who is also the requester, so nobody would be told. Operators also want an on-call inbox to receive requests without being an approver. Outbox events previously had a single consumer, the orchestrator, which completed event types it did not handle.
## Decision
1. The maintenance worker's notifier owns `approval.requested`. The orchestrator claims every outbox event except those types (`outbox_claim_filtered`, migration 0014), so neither consumer can take the other's events.
2. Recipients are members whose role has `approval:decide`, minus the requester unless `allow_self_approval`, plus `organizations.settings.approval_notification_emails` (at most 5, edited in Organisation settings with `org:update`). Addresses are de-duplicated case-insensitively.
3. Each send uses Resend `POST /emails` with an `Idempotency-Key` of `approval:{id}:{template}:{recipient hash}`. `notification_attempts` stores the recipient hash and a masked hint, never the address. A row already `sent` is never sent again.
4. Rate limits, 5xx, timeouts and transport errors keep the outbox event for retry with backoff (8 attempts, then dead letter). Rejections (4xx) are recorded on the attempt and not retried.
5. The notifier polls `GET /emails/{id}` for 24 hours and stores Resend's `last_event` as `delivery_status`, shown per recipient on the approval page.
6. Without `RESEND_API_KEY` and `EMAIL_FROM`, attempts are recorded `failed` with `email.not_configured`; nothing is reported as sent.
7. Only the approval's own event (payload carries `approval_id`) is mailed; the release transition event of the same name is acknowledged without sending.
## Rationale
- A request nobody sees expires silently after 86 400 s; extra recipients close that gap without granting approval rights.
- Idempotency in both the database and the provider prevents duplicate emails across retries and replicas.
## Consequences
| Positive | Negative |
| --- | --- |
| Approvers and on-call are told within seconds | Extra recipients are plain addresses in organisation settings (not in audit or notification rows) |
| Delivery is visible, not assumed | Resend `last_event` polling adds one API call per email for up to 24 h |
Rejected: emailing from the control-plane request path (couples request latency to Resend), storing addresses in `notification_attempts` (unnecessary personal data), Resend webhooks for delivery (needs another public endpoint; polling is enough at this volume).
## Related
- [ADR-021](adr-021-pass-streak-hysteresis.md)
- [approval-workflow](../08-release-management/approval-workflow.md)