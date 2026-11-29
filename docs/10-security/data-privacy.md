# Data Privacy

## Purpose

Define what personal data ReleaseMind holds, why, and for how long.

## Scope

All stored data. Retention mechanics in [data-retention](../06-database/data-retention.md).

## Data inventory

| Data | Category | Purpose | Retention |
| --- | --- | --- | --- |
| User email, name | Personal | authentication, notifications | membership + 30 days |
| Clerk subject id | Pseudonymous | identity linking | as above |
| `identity_id` hash | Pseudonymous | unique exposure counting | 30 days (events) |
| IP hash in audit (optional) | Pseudonymous | abuse investigation | 24 months |
| Release/telemetry metrics | Business, aggregated | product function | 30 days raw / 180 days windows |
| Audit log | Business, actor ids | accountability | 24 months |
| Integration credentials | Secret | integration function | until removed |
| Email delivery records | Personal (recipient) | deliverability | 90 days |

## Principles

1. **Minimise:** no analytics SDKs, no session recording, no device fingerprinting in v1.
2. **Hash early:** raw identity ids never persist; only salted hashes.
3. **No PII in telemetry attributes:** stripped at ingest.
4. **No PII in logs.**
5. **Purpose limitation:** telemetry exists to evaluate releases, not to profile users.
6. **No cross-customer aggregation** of business metrics without explicit opt-in (not offered in v1).

## Data subject requests

| Request | Handling |
| --- | --- |
| Access | export the user's profile, memberships, audit entries where they are the actor |
| Erasure | delete profile; anonymise actor references to `deleted_user` while keeping action records (audit integrity override, documented) |
| Rectification | update profile; audit rows immutable |

Erasure cannot remove audit rows: they are the organisational record. The privacy notice must state this clearly, and hashed actor ids limit exposure.

## Sub-processors

| Provider | Data | Region |
| --- | --- | --- |
| Clerk | auth identity | US/EU per config (UNVERIFIED specifics) |
| Supabase | all platform data | project region (choose EU for EU customers) |
| Upstash | counters, locks | project region |
| Vercel | frontend assets, logs | edge/region |
| Render | backend runtime, logs | region |
| Flagsmith | feature configuration | provider-hosted |
| Resend | email addresses, content | US |
| Better Stack | logs, monitors | region per plan |

> **UNVERIFIED:** exact sub-processor sub-regions and DPAs require review of each provider's current documentation (verified 2026-11-28 at a docs level only).

## Regional considerations

Data residency is not offered in v1: one Supabase project region. Customers with residency requirements are out of scope until a region-per-tenant design exists.

## Deletion

Organisation deletion removes tenant data in dependency order (documented in [data-retention](../06-database/data-retention.md)) with a 30-day soft-delete window. Backups age out per provider retention.

## Acceptance criteria

- Inventory matches the schema.
- Stripping and hashing tested.
- Privacy notice covers audit retention exception.

## Related documents

- [secret-management](secret-management.md)
- [data-retention](../06-database/data-retention.md)
