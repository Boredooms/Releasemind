# Integrations Schema

## Purpose

Define provider connection storage (with encrypted credentials), drift records and raw webhook deliveries.

## Scope

`integrations`, `integration_drift`, `webhook_deliveries`.

## integrations

```sql
CREATE TABLE integrations (
  id                    uuid PRIMARY KEY,
  organization_id       uuid NOT NULL REFERENCES organizations(id) ON DELETE RESTRICT,
  project_id            uuid,                     -- null for org-level (GitHub)
  provider              text NOT NULL CHECK (provider IN ('flagsmith','github')),
  status                text NOT NULL DEFAULT 'connected'
                          CHECK (status IN ('connected','invalid_credentials','unreachable','partial','drift')),
  external_account      text,                     -- e.g. 'payflow' (GitHub account)
  external_project_id   text,                     -- Flagsmith project id
  external_environment  text,                     -- Flagsmith environment name
  credential_ciphertext bytea,                    -- AES-256-GCM
  credential_nonce      bytea,
  credential_key_version smallint,
  credential_prefix     text,                     -- last 4 chars for display
  metadata              jsonb NOT NULL DEFAULT '{}'::jsonb,
  last_checked_at       timestamptz,
  last_error            text,
  last_error_class      text,
  created_by            uuid REFERENCES users(id),
  created_at            timestamptz NOT NULL DEFAULT now(),
  updated_at            timestamptz NOT NULL DEFAULT now(),
  deleted_at            timestamptz
);
CREATE UNIQUE INDEX uq_integrations_provider_project
  ON integrations (organization_id, provider, COALESCE(project_id, '00000000-0000-0000-0000-000000000000'::uuid))
  WHERE deleted_at IS NULL;
CREATE INDEX idx_integrations_org ON integrations (organization_id) WHERE deleted_at IS NULL;
```

Notes:

- `COALESCE(project_id, …)` in the unique index prevents duplicate GitHub installations while allowing one Flagsmith integration per project.
- Credential fields are null after disconnect (`credential_ciphertext = NULL`), satisfying "destroy on delete".
- `metadata` holds non-secret provider facts (installation id, repo list count, environment key suffix).

## integration_drift

```sql
CREATE TABLE integration_drift (
  id              uuid PRIMARY KEY,
  organization_id uuid NOT NULL,
  project_id      uuid NOT NULL,
  release_id      uuid,
  integration_id  uuid NOT NULL REFERENCES integrations(id),
  class           text NOT NULL CHECK (class IN ('exposure_changed','feature_disabled','segment_deleted','cosmetic')),
  desired_state   jsonb NOT NULL,
  observed_state  jsonb NOT NULL,
  detected_at     timestamptz NOT NULL DEFAULT now(),
  resolved_at     timestamptz,
  resolution      text CHECK (resolution IN ('restored_by_system','fixed_by_user','accepted')),
  UNIQUE (release_id, detected_at, class)
);
CREATE INDEX idx_drift_open ON integration_drift (organization_id, detected_at DESC)
  WHERE resolved_at IS NULL;
```

## webhook_deliveries

```sql
CREATE TABLE webhook_deliveries (
  id              uuid PRIMARY KEY,
  provider        text NOT NULL CHECK (provider IN ('github','flagsmith')),
  delivery_id     text NOT NULL,
  event_type      text NOT NULL,
  organization_id uuid,
  installation_id bigint,
  payload         jsonb NOT NULL,
  signature_valid boolean NOT NULL,
  processed_at    timestamptz,
  error           text,
  received_at     timestamptz NOT NULL DEFAULT now(),
  UNIQUE (provider, delivery_id)
);
CREATE INDEX idx_webhook_received ON webhook_deliveries (received_at DESC);
```

Payload stored for 30 days for diagnosis; bodies contain no secrets (GitHub signs, does not send tokens).

## Access patterns

| Query | Path |
| --- | --- |
| Integrations for org | `idx_integrations_org` |
| Resolve webhook → project | `integrations.metadata->>'installation_id'` with a GIN index if volume requires |
| Open drift banner | `idx_drift_open` |
| Webhook duplicate check | unique `(provider, delivery_id)` |

## Retention

- `integrations`: soft deleted; row retained 90 days for audit then purged (credentials already nulled).
- `integration_drift`: 180 days.
- `webhook_deliveries`: 30 days (payload truncated to 32 KiB at write).

## Security considerations

- The token is encrypted with AAD = `integration.id`; decrypting with another row's AAD fails.
- `credential_prefix` is display-only and must never be the whole token.
- Webhook payloads may contain PR titles and emails; they are tenant data and RLS-scoped via `organization_id` when known.

## Testing considerations

- Ciphertext cannot be decrypted with a different AAD.
- Disconnect nulls credential and pauses dependent releases.
- Duplicate delivery id is rejected by unique constraint, not application logic alone.

## Acceptance criteria

- No plaintext credential anywhere in the database or logs.
- Drift rows always contain both desired and observed snapshots.
- Webhook delivery retention job verified.

## Related documents

- [integration-secret-management](../07-integrations/integration-secret-management.md)
- [flagsmith-drift-detection](../07-integrations/flagsmith-drift-detection.md)
