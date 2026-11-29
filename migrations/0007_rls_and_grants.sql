-- Row level security: fail-closed on app.organization_id (docs/06-database/row-level-security.md).
DO $$
DECLARE t text;
BEGIN
  FOREACH t IN ARRAY ARRAY[
    'memberships','membership_invitations','projects','api_keys','integrations','integration_drift',
    'releases','release_changes','release_flags','release_operations','rollout_stages','release_policies',
    'approvals','release_decisions','notification_attempts','telemetry_events','telemetry_windows',
    'incidents','autopsy_reports','audit_logs','outbox_events','background_jobs','idempotency_keys']
  LOOP
    EXECUTE format('ALTER TABLE %I ENABLE ROW LEVEL SECURITY', t);
    EXECUTE format('ALTER TABLE %I FORCE ROW LEVEL SECURITY', t);
    EXECUTE format($p$CREATE POLICY %I ON %I
      USING (organization_id = nullif(current_setting('app.organization_id', true), '')::uuid)
      WITH CHECK (organization_id = nullif(current_setting('app.organization_id', true), '')::uuid)$p$,
      t || '_tenant_isolation', t);
  END LOOP;
END $$;

ALTER TABLE organizations ENABLE ROW LEVEL SECURITY;
ALTER TABLE organizations FORCE ROW LEVEL SECURITY;
CREATE POLICY organizations_tenant_isolation ON organizations
  USING (id = nullif(current_setting('app.organization_id', true), '')::uuid)
  WITH CHECK (id = nullif(current_setting('app.organization_id', true), '')::uuid);

ALTER TABLE webhook_deliveries ENABLE ROW LEVEL SECURITY;
ALTER TABLE webhook_deliveries FORCE ROW LEVEL SECURITY;
CREATE POLICY webhook_deliveries_tenant_isolation ON webhook_deliveries
  USING (organization_id IS NULL OR organization_id = nullif(current_setting('app.organization_id', true), '')::uuid)
  WITH CHECK (organization_id IS NULL OR organization_id = nullif(current_setting('app.organization_id', true), '')::uuid);

-- Table privileges for the application role.
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO releasemind_app;
REVOKE UPDATE, DELETE, TRUNCATE ON audit_logs FROM releasemind_app;
REVOKE UPDATE, DELETE, TRUNCATE ON release_decisions FROM releasemind_app;
GRANT SELECT ON ALL TABLES IN SCHEMA public TO releasemind_readonly;

-- Memberships are tenant-scoped, but the auth layer must resolve them before a tenant is known.
-- These SECURITY DEFINER functions are the only cross-tenant reads, scoped to one user.
CREATE OR REPLACE FUNCTION resolve_memberships(p_user_id uuid)
RETURNS TABLE (organization_id uuid, role text, organization_name text, organization_slug text)
LANGUAGE sql SECURITY DEFINER SET search_path = public AS $$
  SELECT m.organization_id, m.role, o.name, o.slug
  FROM memberships m JOIN organizations o ON o.id = m.organization_id
  WHERE m.user_id = p_user_id AND o.deleted_at IS NULL
  ORDER BY m.created_at
$$;
REVOKE ALL ON FUNCTION resolve_memberships(uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION resolve_memberships(uuid) TO releasemind_app;