-- Cross-tenant lookups needed before a tenant is known. SECURITY DEFINER, narrow, app-role only.

-- API key authentication: the caller supplies prefix + sha256(full key); nothing else is readable.
CREATE OR REPLACE FUNCTION api_key_lookup(p_prefix text, p_hash text)
RETURNS TABLE (key_id uuid, organization_id uuid, project_id uuid, revoked boolean)
LANGUAGE sql SECURITY DEFINER SET search_path = public AS $$
  SELECT k.id, k.organization_id, k.project_id, (k.revoked_at IS NOT NULL)
  FROM api_keys k
  WHERE k.prefix = p_prefix AND k.key_hash = p_hash
$$;

-- Last-used is written at most once per minute per key (docs/06-database/api-keys-schema.md).
CREATE OR REPLACE FUNCTION api_key_touch(p_id uuid) RETURNS void
LANGUAGE sql SECURITY DEFINER SET search_path = public AS $$
  UPDATE api_keys SET last_used_at = now()
  WHERE id = p_id AND (last_used_at IS NULL OR last_used_at < now() - interval '1 minute')
$$;

-- Stage windows whose boundary has passed, across tenants, for the window closer.
CREATE OR REPLACE FUNCTION due_stage_windows(p_now timestamptz, p_limit integer)
RETURNS TABLE (organization_id uuid, release_id uuid, stage_id uuid, window_started_at timestamptz, window_closes_at timestamptz)
LANGUAGE sql SECURITY DEFINER SET search_path = public AS $$
  SELECT s.organization_id, s.release_id, s.id, s.window_started_at, s.window_closes_at
  FROM rollout_stages s
  JOIN releases r ON r.id = s.release_id
  WHERE s.status = 'active' AND s.window_closes_at IS NOT NULL AND s.window_closes_at <= p_now
    AND r.status IN ('running') AND r.deleted_at IS NULL
  ORDER BY s.window_closes_at
  LIMIT GREATEST(p_limit, 1)
$$;

REVOKE ALL ON FUNCTION api_key_lookup(text, text) FROM PUBLIC;
REVOKE ALL ON FUNCTION api_key_touch(uuid) FROM PUBLIC;
REVOKE ALL ON FUNCTION due_stage_windows(timestamptz, integer) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION api_key_lookup(text, text) TO releasemind_app;
GRANT EXECUTE ON FUNCTION api_key_touch(uuid) TO releasemind_app;
GRANT EXECUTE ON FUNCTION due_stage_windows(timestamptz, integer) TO releasemind_app;
