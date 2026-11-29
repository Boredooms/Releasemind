# Integration Secret Management

## Purpose

Define how provider credentials are stored, encrypted, used, rotated and destroyed.

## Scope

Credentials for Flagsmith, GitHub, Resend, Clerk and internal services. General policy in [secret-management](../10-security/secret-management.md).

## Classification

| Secret | Class | Store | Lifetime |
| --- | --- | --- | --- |
| Flagsmith org token (per integration) | tenant secret | encrypted DB column | until disconnect/rotate |
| Flagsmith environment key | tenant secret (public by design) | encrypted DB column | with integration |
| GitHub App private key | platform secret | env | until rotated |
| GitHub webhook secret | platform secret | env | until rotated |
| Resend API key | platform secret | env | until rotated |
| Clerk secret key (if used) | platform secret | env | until rotated |
| `INTERNAL_SERVICE_SECRET` | platform secret | env | quarterly |
| `ENCRYPTION_KEY` | root key | env | annual, versioned |

Rule: tenant secrets live in the database (so multiple customers can each have their own), platform secrets live in the deployment environment. Never the reverse.

## Envelope encryption

```text
ciphertext = AES-256-GCM(key = ENCRYPTION_KEY[v], nonce = random 12 bytes, plaintext = token, aad = integration.id)
stored: credential_ciphertext, credential_nonce, credential_key_version
```

- AAD binds the ciphertext to the integration row: copying it to another row makes decryption fail.
- Key version enables rotation: new writes use the current version; reads use the stored version.
- Decryption happens per call in memory; the plaintext is dropped at the end of the request.

## Rotation procedures

**Flagsmith token (tenant)**

1. Admin generates a new token in Flagsmith.
2. Admin reconnects via the UI (`POST /integrations/flagsmith`), which replaces the ciphertext and audits `integration.updated`.
3. Old token revoked in Flagsmith after one successful validation.

**Encryption key (platform)**

1. Generate key v2, add to env alongside v1 (`ENCRYPTION_KEY_V2`).
2. New writes use v2.
3. Run the re-encryption job: read each integration with v1, write with v2.
4. Verify no rows remain at v1 (`SELECT count(*) WHERE credential_key_version = 1`).
5. Remove v1 from env.

**GitHub / Resend / internal**

1. Create the new credential at the provider.
2. Update the Render environment variable (secret, not plain).
3. Trigger a rolling restart.
4. Verify with a live call.
5. Revoke the old credential.

Dual-accept is implemented only for `INTERNAL_SERVICE_SECRET` (both old and new valid for 24 h) because internal calls are the only ones that cannot be drained instantly.

## Destruction

On disconnect: `credential_ciphertext = NULL`, `credential_nonce = NULL`, `credential_key_version = NULL`, `credential_destroyed_at = now()`. The row is retained for audit without the secret. Backups may still contain the ciphertext until the backup retention expires — documented in [data-privacy](../10-security/data-privacy.md).

## Access control

| Actor | Can read secret | Can use secret |
| --- | --- | --- |
| Admin (UI) | no (masked) | no (server-side only) |
| control-plane | no (only stores) | no |
| release-orchestrator | yes (decrypt) | yes |
| support engineer | no | no |

Decryption capability is compiled into the orchestrator only; the control plane writes ciphertext but never decrypts.

## Leak prevention

| Vector | Control |
| --- | --- |
| Logs | redaction filter on keys named `token|key|secret|authorization` |
| Error messages | provider bodies truncated and scrubbed |
| Traces | no attribute carries a credential |
| API responses | only `credential_prefix` (last 4) |
| Frontend bundle | CI grep for known prefixes and long base64 strings |
| Git | pre-commit hook scanning for provider token patterns |

## Testing

- Encryption round-trip with AAD mismatch failing.
- Rotation job idempotent and resumable.
- API responses contain no field matching a 32+ char random pattern.
- CI secret scan passes.

## Dependencies

[secret-management](../10-security/secret-management.md).

## Acceptance criteria

- No plaintext tenant secret in DB, logs, traces or responses.
- Every rotation documented and tested at least once in staging.
- Disconnect destroys ciphertext.

## Related documents

- [encryption](../10-security/encryption.md)
- [integrations-overview](integrations-overview.md)
