-- Organisations that have approvals past their TTL. The sweep then runs per tenant under RLS.
CREATE OR REPLACE FUNCTION orgs_with_expired_approvals(p_now timestamptz)
RETURNS TABLE (organization_id uuid)
LANGUAGE sql SECURITY DEFINER SET search_path = public AS $$
  SELECT DISTINCT a.organization_id FROM approvals a WHERE a.status = 'pending' AND a.expires_at <= p_now
$$;

-- Organisations with an unresolved integration state that the reconcile loop should re-check.
CREATE OR REPLACE FUNCTION orgs_with_active_releases()
RETURNS TABLE (organization_id uuid, release_id uuid, project_id uuid)
LANGUAGE sql SECURITY DEFINER SET search_path = public AS $$
  SELECT r.organization_id, r.id, r.project_id FROM releases r
  WHERE r.status IN ('running','awaiting_approval','paused') AND r.deleted_at IS NULL
$$;

REVOKE ALL ON FUNCTION orgs_with_expired_approvals(timestamptz) FROM PUBLIC;
REVOKE ALL ON FUNCTION orgs_with_active_releases() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION orgs_with_expired_approvals(timestamptz) TO releasemind_app;
GRANT EXECUTE ON FUNCTION orgs_with_active_releases() TO releasemind_app;
