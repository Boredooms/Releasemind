-- AI usage metering (docs/adr/adr-020-ai-analysis-boundaries.md): every model call is recorded per tenant.
-- AI output is advisory text; no column or code path lets it change a release.
CREATE TABLE ai_usage (
  id                uuid PRIMARY KEY,
  organization_id   uuid NOT NULL REFERENCES organizations(id) ON DELETE RESTRICT,
  release_id        uuid,
  user_id           uuid REFERENCES users(id),
  purpose           text NOT NULL CHECK (purpose IN ('release_insight','usage_overview')),
  model             text NOT NULL CHECK (length(model) <= 120),
  prompt_tokens     integer NOT NULL DEFAULT 0 CHECK (prompt_tokens >= 0),
  completion_tokens integer NOT NULL DEFAULT 0 CHECK (completion_tokens >= 0),
  total_tokens      integer NOT NULL DEFAULT 0 CHECK (total_tokens >= 0),
  latency_ms        integer NOT NULL DEFAULT 0 CHECK (latency_ms >= 0),
  status            text NOT NULL CHECK (status IN ('ok','error')),
  error_class       text,
  created_at        timestamptz NOT NULL DEFAULT now(),
  FOREIGN KEY (organization_id, release_id) REFERENCES releases (organization_id, id) ON DELETE SET NULL (release_id)
);
CREATE INDEX idx_ai_usage_org_time ON ai_usage (organization_id, created_at DESC);

ALTER TABLE ai_usage ENABLE ROW LEVEL SECURITY;
ALTER TABLE ai_usage FORCE ROW LEVEL SECURITY;
CREATE POLICY ai_usage_tenant_isolation ON ai_usage
  USING (organization_id = nullif(current_setting('app.organization_id', true), '')::uuid)
  WITH CHECK (organization_id = nullif(current_setting('app.organization_id', true), '')::uuid);

-- Append-only metering: the application may insert and read, never edit or delete.
GRANT SELECT, INSERT ON ai_usage TO releasemind_app;
GRANT SELECT ON ai_usage TO releasemind_readonly;
