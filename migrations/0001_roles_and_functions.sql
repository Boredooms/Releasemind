-- Roles and shared functions. Docs: 06-database/database-conventions.md, row-level-security.md
DO $$ BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'releasemind_app') THEN
    CREATE ROLE releasemind_app NOLOGIN;
  END IF;
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'releasemind_readonly') THEN
    CREATE ROLE releasemind_readonly NOLOGIN;
  END IF;
END $$;

-- The connecting role must be able to SET ROLE releasemind_app (RLS is enforced for that role).
DO $$ BEGIN
  EXECUTE format('GRANT releasemind_app TO %I', current_user);
EXCEPTION WHEN OTHERS THEN NULL;
END $$;

GRANT USAGE ON SCHEMA public TO releasemind_app, releasemind_readonly;

CREATE OR REPLACE FUNCTION set_updated_at() RETURNS trigger AS $$
BEGIN NEW.updated_at = now(); RETURN NEW; END $$ LANGUAGE plpgsql;