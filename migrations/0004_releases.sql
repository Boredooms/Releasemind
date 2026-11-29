CREATE TABLE releases (
  id                    uuid PRIMARY KEY,
  organization_id       uuid NOT NULL REFERENCES organizations(id) ON DELETE RESTRICT,
  project_id            uuid NOT NULL,
  name                  text NOT NULL CHECK (length(name) BETWEEN 3 AND 120),
  environment           text NOT NULL CHECK (environment IN ('development','staging','production')),
  status                text NOT NULL DEFAULT 'draft' CHECK (status IN
                          ('draft','analyzing','ready','running','awaiting_approval','paused',
                           'rolling_back','rolled_back','completed','cancelled','failed')),
  risk_level            text CHECK (risk_level IN ('low','medium','high','critical')),
  risk_score            smallint CHECK (risk_score BETWEEN 0 AND 100),
  risk_rules_version    smallint,
  risk_signals          jsonb,
  current_stage_id      uuid,
  current_percentage    smallint CHECK (current_percentage BETWEEN 0 AND 100),
  target_percentage     smallint CHECK (target_percentage BETWEEN 0 AND 100),
  kill_switch_active    boolean NOT NULL DEFAULT false,
  policy_snapshot       jsonb NOT NULL CHECK (jsonb_typeof(policy_snapshot) = 'object'),
  policy_snapshot_hash  text NOT NULL,
  window_seconds        integer NOT NULL CHECK (window_seconds BETWEEN 60 AND 86400),
  version               integer NOT NULL DEFAULT 1,
  created_by            uuid REFERENCES users(id),
  started_at            timestamptz,
  completed_at          timestamptz,
  created_at            timestamptz NOT NULL DEFAULT now(),
  updated_at            timestamptz NOT NULL DEFAULT now(),
  deleted_at            timestamptz,
  FOREIGN KEY (organization_id, project_id) REFERENCES projects (organization_id, id) ON DELETE RESTRICT,
  UNIQUE (organization_id, id)
);
CREATE UNIQUE INDEX uq_releases_project_name ON releases (project_id, lower(name)) WHERE deleted_at IS NULL;
-- Invariant: one open release per project. 'Open' = a rollout is in flight (draft/ready releases may coexist).
CREATE UNIQUE INDEX uq_releases_one_open_per_project ON releases (project_id)
  WHERE deleted_at IS NULL AND status IN ('running','awaiting_approval','paused','rolling_back');
CREATE INDEX idx_releases_org_created ON releases (organization_id, created_at DESC);
CREATE INDEX idx_releases_active ON releases (organization_id, status) WHERE status IN ('running','awaiting_approval','paused');
CREATE INDEX idx_releases_project ON releases (project_id, created_at DESC);

CREATE TABLE rollout_stages (
  id                uuid PRIMARY KEY,
  organization_id   uuid NOT NULL,
  release_id        uuid NOT NULL,
  position          smallint NOT NULL CHECK (position BETWEEN 1 AND 8),
  percentage        smallint NOT NULL CHECK (percentage BETWEEN 1 AND 100),
  status            text NOT NULL DEFAULT 'pending' CHECK (status IN
                      ('pending','proposed','awaiting_approval','authorized','applying',
                       'active','paused','rolled_back','failed','skipped')),
  threshold_overrides jsonb CHECK (threshold_overrides IS NULL OR jsonb_typeof(threshold_overrides) = 'object'),
  window_seconds    integer CHECK (window_seconds BETWEEN 60 AND 86400),
  requires_approval boolean NOT NULL DEFAULT true,
  activated_at      timestamptz,
  window_started_at timestamptz,
  window_closes_at  timestamptz,
  completed_at      timestamptz,
  created_at        timestamptz NOT NULL DEFAULT now(),
  updated_at        timestamptz NOT NULL DEFAULT now(),
  FOREIGN KEY (organization_id, release_id) REFERENCES releases (organization_id, id) ON DELETE CASCADE,
  UNIQUE (organization_id, id),
  UNIQUE (release_id, position),
  UNIQUE (release_id, percentage)
);
CREATE INDEX idx_stages_release ON rollout_stages (release_id, position);
CREATE INDEX idx_stages_open_window ON rollout_stages (window_closes_at) WHERE status = 'active';
CREATE UNIQUE INDEX uq_stages_one_active ON rollout_stages (release_id) WHERE status = 'active';

CREATE TABLE release_changes (
  id              uuid PRIMARY KEY,
  organization_id uuid NOT NULL,
  release_id      uuid NOT NULL,
  provider        text NOT NULL DEFAULT 'github' CHECK (provider IN ('github','manual')),
  pr_number       integer,
  commit_sha      text,
  commit_range    text,
  title           text,
  author          text,
  files_changed   integer,
  additions       integer,
  deletions       integer,
  changed_paths   jsonb,
  ci_status       text CHECK (ci_status IN ('success','failure','pending','unknown')),
  created_at      timestamptz NOT NULL DEFAULT now(),
  FOREIGN KEY (organization_id, release_id) REFERENCES releases (organization_id, id) ON DELETE CASCADE,
  UNIQUE (release_id, provider, commit_sha)
);
CREATE INDEX idx_changes_release ON release_changes (release_id);

CREATE TABLE release_flags (
  id              uuid PRIMARY KEY,
  organization_id uuid NOT NULL,
  release_id      uuid NOT NULL,
  feature_key     text NOT NULL,
  segment_key     text,
  segment_id      bigint,
  environment     text NOT NULL,
  created_at      timestamptz NOT NULL DEFAULT now(),
  FOREIGN KEY (organization_id, release_id) REFERENCES releases (organization_id, id) ON DELETE CASCADE,
  UNIQUE (release_id, feature_key)
);

CREATE TABLE release_operations (
  id                uuid PRIMARY KEY,
  organization_id   uuid NOT NULL,
  release_id        uuid NOT NULL,
  stage_id          uuid,
  operation_type    text NOT NULL CHECK (operation_type IN ('apply_percentage','verify','rollback','kill_switch','probe')),
  operation_key     text NOT NULL,
  attempt           smallint NOT NULL DEFAULT 1,
  status            text NOT NULL CHECK (status IN ('in_flight','applied','failed','orphaned','no_op')),
  desired_state     jsonb NOT NULL,
  observed_state    jsonb,
  provider_request_id text,
  provider_status   smallint,
  error_code        text,
  error_message     text,
  started_at        timestamptz NOT NULL DEFAULT now(),
  completed_at      timestamptz,
  verified_at       timestamptz,
  FOREIGN KEY (organization_id, release_id) REFERENCES releases (organization_id, id) ON DELETE RESTRICT,
  UNIQUE (operation_key),
  CONSTRAINT ck_applied_requires_verified CHECK (status <> 'applied' OR verified_at IS NOT NULL)
);
CREATE INDEX idx_operations_release ON release_operations (release_id, started_at DESC);
CREATE INDEX idx_operations_inflight ON release_operations (started_at) WHERE status = 'in_flight';

CREATE TABLE release_policies (
  id                        uuid PRIMARY KEY,
  organization_id           uuid NOT NULL REFERENCES organizations(id) ON DELETE RESTRICT,
  project_id                uuid,
  release_id                uuid,
  scope                     text NOT NULL CHECK (scope IN ('organization','project','release')),
  max_payment_failure_rate  numeric(5,2) NOT NULL DEFAULT 1.50 CHECK (max_payment_failure_rate BETWEEN 0 AND 100),
  max_error_rate            numeric(5,2) NOT NULL DEFAULT 2.00 CHECK (max_error_rate BETWEEN 0 AND 100),
  max_p95_latency_ms        integer NOT NULL DEFAULT 500 CHECK (max_p95_latency_ms BETWEEN 1 AND 600000),
  minimum_sample_count      integer NOT NULL DEFAULT 100 CHECK (minimum_sample_count BETWEEN 0 AND 1000000),
  approval_required_for_every_stage boolean NOT NULL DEFAULT true,
  approval_ttl_seconds      integer NOT NULL DEFAULT 86400 CHECK (approval_ttl_seconds BETWEEN 300 AND 604800),
  auto_advance              boolean NOT NULL DEFAULT false,
  rollback_mode             text NOT NULL DEFAULT 'previous_percentage' CHECK (rollback_mode IN ('previous_percentage','disable_feature')),
  rollback_requires_approval boolean NOT NULL DEFAULT true,
  auto_rollback_on_block    boolean NOT NULL DEFAULT false,
  kill_switch_enabled       boolean NOT NULL DEFAULT true,
  protected_checks          text[] NOT NULL DEFAULT '{payment_failure_rate,error_rate,p95_latency,sample_sufficiency}',
  created_at                timestamptz NOT NULL DEFAULT now(),
  updated_at                timestamptz NOT NULL DEFAULT now(),
  FOREIGN KEY (organization_id, project_id) REFERENCES projects (organization_id, id) ON DELETE RESTRICT,
  FOREIGN KEY (organization_id, release_id) REFERENCES releases (organization_id, id) ON DELETE CASCADE,
  CONSTRAINT ck_policy_scope CHECK (
    (scope = 'organization' AND project_id IS NULL AND release_id IS NULL) OR
    (scope = 'project'      AND project_id IS NOT NULL AND release_id IS NULL) OR
    (scope = 'release'      AND project_id IS NOT NULL AND release_id IS NOT NULL))
);
CREATE UNIQUE INDEX uq_policy_org_default ON release_policies (organization_id) WHERE scope = 'organization';
CREATE UNIQUE INDEX uq_policy_project ON release_policies (project_id) WHERE scope = 'project';
CREATE UNIQUE INDEX uq_policy_release ON release_policies (release_id) WHERE scope = 'release';

CREATE TRIGGER trg_releases_updated BEFORE UPDATE ON releases FOR EACH ROW EXECUTE FUNCTION set_updated_at();
CREATE TRIGGER trg_stages_updated BEFORE UPDATE ON rollout_stages FOR EACH ROW EXECUTE FUNCTION set_updated_at();
CREATE TRIGGER trg_policies_updated BEFORE UPDATE ON release_policies FOR EACH ROW EXECUTE FUNCTION set_updated_at();