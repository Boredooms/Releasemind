# Encryption

## Purpose

Define encryption requirements for data in transit, at rest and at the application level.

## Scope

Transport, database, application-level secrets, backups.

## In transit

| Path | Requirement |
| --- | --- |
| Browser → Vercel/API | TLS 1.2+, HSTS in production, secure cookies for Clerk |
| Service → PostgreSQL | `sslmode=require` (verify CA where supported) |
| Service → Redis | `rediss://` outside local |
| Service → providers | HTTPS only, certificate validation via Rustls webpki roots |
| Service → service | HTTPS on public hosts; HMAC additionally |
| OTLP export | HTTPS |

No plaintext HTTP anywhere outside `localhost`.

## At rest

| Data | Protection |
| --- | --- |
| PostgreSQL volume | provider-managed encryption at rest (Supabase) |
| Backups | provider-managed encryption |
| Redis | provider-managed; assume it may be unencrypted → never store secrets |
| Logs | provider-managed storage; no secrets by policy |
| Local dev | none required (no real data) |

> **UNVERIFIED:** Supabase encryption-at-rest specifics are provider-managed and plan-dependent; confirm in the dashboard for compliance claims.

## Application-level encryption

Only for provider credentials (see [integration-secret-management](../07-integrations/integration-secret-management.md)):

```text
AES-256-GCM
key: 32 bytes from ENCRYPTION_KEY (base64), versioned
nonce: 12 random bytes per write
AAD: integration.id
```

Other data is not application-encrypted in v1. Rationale: the threat model's main risk is credential theft via logs/API exposure, not disk compromise; adding field encryption everywhere would complicate queries for little benefit at this stage.

## Hashing

| Data | Hash |
| --- | --- |
| API keys | SHA-256 (256-bit random input, no stretching needed) |
| Identity ids in telemetry | SHA-256 with org salt |
| Invitation tokens | SHA-256 |
| IP addresses (audit, optional) | SHA-256 with org salt |

Salts are per-organisation, stored in env/config, never in the database alongside the hashes.

## Key rotation

`ENCRYPTION_KEY_V<n>` with re-encryption job; version recorded per row. Old keys remain valid until re-encryption completes.

## Testing

- Round-trip encryption with wrong AAD fails.
- TLS connection required in non-local config (test asserts a plaintext attempt is rejected by URL validation).
- Hashing is deterministic per org and differs across orgs.

## Acceptance criteria

- No provider credential stored in plaintext.
- TLS enforced by configuration validation.
- Rotation procedure tested.

## Related documents

- [secret-management](secret-management.md)
- [data-privacy](data-privacy.md)
