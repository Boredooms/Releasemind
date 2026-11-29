# Threat Model

## Purpose

Enumerate threats with attack path, impact, control and test.

## Scope

ReleaseMind platform threats.

## Threats

### T1 Cross-tenant data access

- **Path:** manipulate ids, headers or filters to read another organisation's release.
- **Impact:** critical (data exposure, release manipulation).
- **Control:** SEC-02/03 — scope from membership, `organization_id` predicate, RLS, 404 semantics.
- **Test:** 12-resource cross-tenant matrix.

### T2 Stolen API token (telemetry key)

- **Path:** leaked `rm_tel_` key allows event injection.
- **Impact:** medium (false evidence).
- **Control:** project scope, revocation, rate limits, key prefix + hash storage, rotation UI.
- **Test:** revoked key rejected; cross-project write rejected.

### T3 Forged webhook

- **Path:** POST /webhooks/github without valid signature.
- **Impact:** medium (fake change context, enrichment abuse).
- **Control:** HMAC over raw body, constant-time compare, verify before parse.
- **Test:** tampered body 403, zero writes.

### T4 Unauthorised rollout approval

- **Path:** developer approves, or requester self-approves.
- **Impact:** high (unapproved exposure).
- **Control:** `approval:decide`, self-approval rule, server-side preconditions.
- **Test:** role matrix + self-approval tests.

### T5 Replay attack

- **Path:** replay an approval or command request.
- **Impact:** medium (duplicate transition).
- **Control:** idempotency keys, approval consumption, internal HMAC timestamps, webhook delivery ids.
- **Test:** replay yields `NoOp`/409.

### T6 Duplicate release transitions

- **Path:** concurrent requests or duplicate events.
- **Impact:** medium (double provider write).
- **Control:** advisory lock, optimistic guard, `operation_key` unique, reconcile.
- **Test:** 20 concurrent advances → 1 write.

### T7 Flagsmith API compromise

- **Path:** leaked organisation token.
- **Impact:** critical (provider control).
- **Control:** encryption at rest, server-only use, no logging, rotation, least-privilege project scopes, audit of every provider call.
- **Test:** secret scan; token never in responses/logs.

### T8 Malicious telemetry

- **Path:** crafted events to make a release look healthy.
- **Impact:** high (unsafe advance).
- **Control:** API key auth, attribution rules, sample sufficiency, `source` labelling, synthetic exclusion in production, anomaly counters.
- **Test:** synthetic in production → `unknown`; unattributed excluded.

### T9 SSRF

- **Path:** user-supplied URL used by the server (e.g. webhook endpoints, provider base URL).
- **Impact:** high (internal network access).
- **Control:** no user-supplied outbound URLs in v1; provider base URLs are env-configured and validated against an allowlist of hosts; no redirect following on provider calls.
- **Test:** integration config rejects arbitrary hosts.

### T10 SQL injection

- **Path:** filter parameters concatenated into SQL.
- **Impact:** critical.
- **Control:** bound parameters only, `query_builder` for dynamic filters, allowlisted sort fields, SQLx compile-time checks.
- **Test:** injection payloads in filters return 422/no results, never 500.

### T11 Broken access control

- **Path:** missing permission check on a route.
- **Impact:** high.
- **Control:** extractor-based permission requirement (compile-time), route × role matrix test, review checklist.
- **Test:** automated matrix.

### T12 Malicious insider

- **Path:** admin disables a failing guardrail or approves everything.
- **Impact:** high.
- **Control:** policy snapshot immutability, audit trail, self-approval rule, no threshold loosening after start.
- **Test:** mid-release policy edit rejected.

### T13 Supply chain compromise

- **Path:** malicious dependency or action.
- **Impact:** critical.
- **Control:** SEC-08, pinned actions, lockfile, `cargo deny`, image scanning.
- **Test:** CI gates.

## Residual risks

| Risk | Accepted because |
| --- | --- |
| Provider outage blocks application | mitigating would require a shadow flag store, violating ADR-007 |
| Free-tier hosting cold starts | documented limitation, not a security risk |
| Email content readable by recipient | transactional by design; no secrets inside |

## Acceptance criteria

- Every threat maps to a control and a test.
- New features add threats or state "no new threat".
- Review per milestone.

## Related documents

- [security-overview](security-overview.md)
- [security-testing](../11-testing/security-testing.md)
