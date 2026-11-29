# API Keys Schema

## Purpose

Define telemetry API key storage with safe verification and revocation.

## Scope

`api_keys`. Usage contract in [api-authentication](../05-api/api-authentication.md).

## Table

```sql
CREATE TABLE api_keys (
  id              uuid PRIMARY KEY,
  organization_id uuid NOT NULL REFERENCES organizations(id) ON DELETE RESTRICT,
  project_id      uuid NOT NULL,
  name            text NOT NULL CHECK (length(name) BETWEEN 2 AND 80),
  prefix          text NOT NULL CHECK (prefix ~ '^[a-z0-9]{8}$'),
  key_hash        text NOT NULL,                  -- sha256 hex of full key
  scopes          text[] NOT NULL DEFAULT '{telemetry:write}'
                    CHECK (scopes <@ ARRAY['telemetry:write']::text[]),
  created_by      uuid REFERENCES users(id),
  created_at      timestamptz NOT NULL DEFAULT now(),
  last_used_at    timestamptz,
  revoked_at      timestamptz,
  revoked_by      uuid REFERENCES users(id),
  FOREIGN KEY (organization_id, project_id)
    REFERENCES projects (organization_id, id) ON DELETE RESTRICT,
  UNIQUE (prefix, key_hash)
);
CREATE INDEX idx_api_keys_project ON api_keys (project_id) WHERE revoked_at IS NULL;
CREATE INDEX idx_api_keys_prefix ON api_keys (prefix) WHERE revoked_at IS NULL;
```

## Key format

`rm_tel_<prefix>_<secret>` where `prefix` is 8 lowercase alphanumeric characters (displayed in the UI) and `secret` is 32 random bytes base64url (~43 chars).

Verification: constant-time compare of `sha256(full_key)` against `key_hash` for the row matched by `prefix`. Because hashing is cheap and the prefix selects one row, no key stretching is required (the secret has 256 bits of entropy).

## Access patterns

| Query | Index |
| --- | --- |
| Verify incoming key | `idx_api_keys_prefix` |
| List project keys | `idx_api_keys_project` |
| Last used update | PK, throttled to once per minute |

## Retention

Revoked keys retained 90 days for audit, then purged. The audit log keeps `api_keys.revoked` with the key id and prefix.

## Security considerations

- Full key shown exactly once at creation; never stored or retrievable.
- Revocation is immediate (row filter on `revoked_at IS NULL`).
- `scopes` limited to telemetry write in v1; a future read scope requires a migration and an ADR amendment.
- Keys are project-scoped; a key cannot attribute events to another project (validated in ingest).

## Testing considerations

- Revoked key rejected within one request.
- Wrong secret with valid prefix rejected.
- Last-used timestamp updates at most once per minute.
- Key from project A cannot write events for a release in project B.

## Acceptance criteria

- No plaintext key is stored anywhere (grep of backup snapshot).
- Prefix collision handling: unique constraint plus retry on generation.
- Rate limiting keyed per `api_key_id`.

## Related documents

- [telemetry-schema](telemetry-schema.md)
- [api-authentication](../05-api/api-authentication.md)
