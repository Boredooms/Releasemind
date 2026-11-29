CREATE TABLE projects (
  id                     uuid PRIMARY KEY,
  organization_id        uuid NOT NULL REFERENCES organizations(id) ON DELETE RESTRICT,
  name                   text NOT NULL CHECK (length(name) BETWEEN 2 AND 80),
  slug                   text NOT NULL CHECK (slug ~ '^[a-z0-9][a-z0-9-]{1,38}[a-z0-9]$'),
  description            text CHECK (length(description) <= 500),
  repository_full_name   text,
  default_branch         text DEFAULT 'main',
  default_environment    text NOT NULL DEFAULT 'production' CHECK (default_environment IN ('development','staging','production')),
  settings               jsonb NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(settings) = 'object'),
  created_by             uuid REFERENCES users(id),
  created_at             timestamptz NOT NULL DEFAULT now(),
  updated_at             timestamptz NOT NULL DEFAULT now(),
  deleted_at             timestamptz,
  UNIQUE (organization_id, id)
);
CREATE UNIQUE INDEX uq_projects_org_slug ON projects (organization_id, slug) WHERE deleted_at IS NULL;
CREATE INDEX idx_projects_org_created ON projects (organization_id, created_at DESC) WHERE deleted_at IS NULL;
CREATE INDEX idx_projects_repo ON projects (organization_id, repository_full_name);

CREATE TABLE integrations (
  id                    uuid PRIMARY KEY,
  organization_id       uuid NOT NULL REFERENCES organizations(id) ON DELETE RESTRICT,
  project_id            uuid,
  provider              text NOT NULL CHECK (provider IN ('flagsmith','github')),
  status                text NOT NULL DEFAULT 'connected' CHECK (status IN ('connected','invalid_credentials','unreachable','partial','drift')),
  external_account      text,
  external_project_id   text,
  external_environment  text,
  credential_ciphertext bytea,
  credential_nonce      bytea,
  credential_key_version smallint,
  credential_prefix     text,
  metadata              jsonb NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(metadata) = 'object'),
  last_checked_at       timestamptz,
  last_error            text,
  last_error_class      text,
  created_by            uuid REFERENCES users(id),
  created_at            timestamptz NOT NULL DEFAULT now(),
  updated_at            timestamptz NOT NULL DEFAULT now(),
  deleted_at            timestamptz,
  UNIQUE (organization_id, id),
  FOREIGN KEY (organization_id, project_id) REFERENCES projects (organization_id, id) ON DELETE RESTRICT
);
CREATE UNIQUE INDEX uq_integrations_provider_project
  ON integrations (organization_id, provider, COALESCE(project_id, '00000000-0000-0000-0000-000000000000'::uuid))
  WHERE deleted_at IS NULL;
CREATE INDEX idx_integrations_org ON integrations (organization_id) WHERE deleted_at IS NULL;

CREATE TABLE api_keys (
  id              uuid PRIMARY KEY,
  organization_id uuid NOT NULL REFERENCES organizations(id) ON DELETE RESTRICT,
  project_id      uuid NOT NULL,
  name            text NOT NULL CHECK (length(name) BETWEEN 2 AND 80),
  prefix          text NOT NULL CHECK (prefix ~ '^[a-z0-9]{8}$'),
  key_hash        text NOT NULL,
  scopes          text[] NOT NULL DEFAULT '{telemetry:write}' CHECK (scopes <@ ARRAY['telemetry:write']::text[]),
  created_by      uuid REFERENCES users(id),
  created_at      timestamptz NOT NULL DEFAULT now(),
  last_used_at    timestamptz,
  revoked_at      timestamptz,
  revoked_by      uuid REFERENCES users(id),
  FOREIGN KEY (organization_id, project_id) REFERENCES projects (organization_id, id) ON DELETE RESTRICT,
  UNIQUE (prefix, key_hash)
);
CREATE INDEX idx_api_keys_project ON api_keys (project_id) WHERE revoked_at IS NULL;
CREATE INDEX idx_api_keys_prefix ON api_keys (prefix) WHERE revoked_at IS NULL;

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

CREATE TRIGGER trg_projects_updated BEFORE UPDATE ON projects FOR EACH ROW EXECUTE FUNCTION set_updated_at();
CREATE TRIGGER trg_integrations_updated BEFORE UPDATE ON integrations FOR EACH ROW EXECUTE FUNCTION set_updated_at();