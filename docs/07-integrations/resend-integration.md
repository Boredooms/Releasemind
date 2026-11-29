# Resend Integration

## Purpose

Define transactional email delivery: which emails, from where, with what failure handling.

## Scope

Outbound email only. Approval semantics in [approval-workflow](../08-release-management/approval-workflow.md).

## Emails sent

| Template | Trigger | Recipients | Contains |
| --- | --- | --- | --- |
| `approval_requested` | approval created | members with `approval:decide` | release, from/to %, expiry, evidence summary, link |
| `approval_decided` | approval decided | requester | decision, actor, reason, link |
| `release_paused` | guardrail BLOCK or drift | release managers + approvers | failing check, observed vs threshold, link |
| `release_completed` | 100 % verified | project members | duration, stage count, link |
| `incident_opened` | incident created | admins + configured extras | severity, trigger, release link |
| `invitation` | member invited | invitee | org name, role, expiry, accept link |

No marketing email. No digest in v1.

## Configuration

| Variable | Purpose |
| --- | --- |
| `RESEND_API_KEY` | API credential (server only) |
| `EMAIL_FROM` | e.g. `ReleaseMind <notifications@releasemind.app>` |
| `APP_BASE_URL` | link base for deep links |

Domain verification (SPF/DKIM) is required in Resend before production sending; without it, delivery is limited to the account owner's address.

> **UNVERIFIED:** sending quotas and daily limits vary by Resend plan. Confirm at <https://resend.com/docs>. ReleaseMind caps itself at 10 emails/minute per organisation and 100/hour globally.

## Sending path

```mermaid
sequenceDiagram
  participant OB as outbox/job
  participant MW as maintenance worker
  participant RS as Resend
  participant DB as PostgreSQL
  MW->>DB: insert notification_attempt (queued, dedupe key)
  MW->>RS: POST /emails
  RS-->>MW: 200 + id
  MW->>DB: status=sent, provider_id
```

Idempotency: unique `(approval_id, template, recipient_hash)`. A duplicate event cannot send twice.

## Message design

- Plain text + minimal HTML; no external images; system font stack.
- Subject pattern: `[ReleaseMind] Approval needed: Payment Engine V2 → 10 %` (≤ 78 chars).
- Body: one-sentence action, three facts (release, environment, exposure change), one primary link, footer with the org name and a link to notification settings.
- No metrics tables in email; the app is the source of detail.
- Unsubscribe: transactional only; no marketing consent needed. A "manage notifications" link goes to settings.

## Failure handling

| Failure | Behaviour |
| --- | --- |
| 4xx (bad request, unverified domain) | mark `failed`, alert; do not retry |
| 429 | retry with `Retry-After` |
| 5xx | retry 3× with backoff |
| Bounce/complaint webhook (roadmap) | record; disable address after repeated hard bounces |

Email failure never blocks a release transition; the UI shows "Notification failed — resend" on the approval detail.

## Privacy

- Recipient addresses come from `users.email`; never logged in plain text (hash for dedupe, mask in logs).
- Email content includes release names and metrics summary but no tokens; links are app URLs requiring sign-in.

## Testing

- Template rendering snapshot tests (text and HTML).
- Job test with a mock Resend server (wiremock).
- Dedupe test: same approval event thrice → one send.

## Dependencies

[maintenance-worker-service](../03-backend/maintenance-worker-service.md).

## Acceptance criteria

- Every listed template exists and is reachable from an event.
- No email contains a secret or a raw metric dump.
- Failures are visible in-app.

## Related documents

- [render-environment-variables](../12-deployment/render-environment-variables.md)
- [notification runbook](../14-operations/monitoring-runbooks.md)
