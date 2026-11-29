-- GitHub enrichment: richer change rows and the cross-tenant lookups the webhook processor needs.
ALTER TABLE release_changes
  ADD COLUMN pr_state text CHECK (pr_state IN ('open','closed','merged')),
  ADD COLUMN pr_url text,
  ADD COLUMN base_branch text,
  ADD COLUMN checks jsonb CHECK (checks IS NULL OR jsonb_typeof(checks) = 'array'),
  ADD COLUMN workflow_runs jsonb CHECK (workflow_runs IS NULL OR jsonb_typeof(workflow_runs) = 'array'),
  ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now();
CREATE TRIGGER trg_release_changes_updated BEFORE UPDATE ON release_changes FOR EACH ROW EXECUTE FUNCTION set_updated_at();
CREATE INDEX idx_changes_sha ON release_changes (commit_sha);

-- Verified, unprocessed deliveries (replays never get here: the ingress dedupes on delivery id).
CREATE OR REPLACE FUNCTION webhook_claim(p_limit integer)
RETURNS TABLE (id uuid, provider text, event_type text, delivery_id text, installation_id bigint, payload jsonb)
LANGUAGE sql SECURITY DEFINER SET search_path = public AS $$
  SELECT w.id, w.provider, w.event_type, w.delivery_id, w.installation_id, w.payload
  FROM webhook_deliveries w
  WHERE w.processed_at IS NULL AND w.signature_valid AND w.provider = 'github'
  ORDER BY w.received_at LIMIT GREATEST(p_limit, 1)
$$;

CREATE OR REPLACE FUNCTION webhook_mark_processed(p_id uuid, p_organization_id uuid, p_error text)
RETURNS void LANGUAGE sql SECURITY DEFINER SET search_path = public AS $$
  UPDATE webhook_deliveries SET processed_at = now(), organization_id = COALESCE(p_organization_id, organization_id), error = left(p_error, 500) WHERE id = p_id
$$;

-- Which tenant projects track a repository (full name match, case-insensitive).
CREATE OR REPLACE FUNCTION projects_for_repository(p_full_name text)
RETURNS TABLE (organization_id uuid, project_id uuid)
LANGUAGE sql SECURITY DEFINER SET search_path = public AS $$
  SELECT p.organization_id, p.id FROM projects p WHERE p.deleted_at IS NULL AND lower(p.repository_full_name) = lower(p_full_name)
$$;

REVOKE ALL ON FUNCTION webhook_claim(integer) FROM PUBLIC;
REVOKE ALL ON FUNCTION webhook_mark_processed(uuid, uuid, text) FROM PUBLIC;
REVOKE ALL ON FUNCTION projects_for_repository(text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION webhook_claim(integer) TO releasemind_app;
GRANT EXECUTE ON FUNCTION webhook_mark_processed(uuid, uuid, text) TO releasemind_app;
GRANT EXECUTE ON FUNCTION projects_for_repository(text) TO releasemind_app;
