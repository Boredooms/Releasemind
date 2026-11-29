CREATE TABLE approvals (
  id              uuid PRIMARY KEY,
  organization_id uuid NOT NULL,
  release_id      uuid NOT NULL,
  stage_id        uuid,
  kind            text NOT NULL CHECK (kind IN ('stage_advance','rollback','kill_switch')),
  from_percentage smallint CHECK (from_percentage BETWEEN 0 AND 100),
  to_percentage   smallint CHECK (to_percentage BETWEEN 0 AND 100),
  status          text NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','approved','rejected','expired','cancelled')),
  requested_by    uuid NOT NULL REFERENCES users(id),
  requested_at    timestamptz NOT NULL DEFAULT now(),
  expires_at      timestamptz NOT NULL,
  decided_by      uuid REFERENCES users(id),
  decided_at      timestamptz,
  consumed_at     timestamptz,
  reason          text CHECK (length(reason) <= 1000),
  decision_id     uuid,
  FOREIGN KEY (organization_id, release_id) REFERENCES releases (organization_id, id) ON DELETE RESTRICT,
  FOREIGN KEY (organization_id, stage_id) REFERENCES rollout_stages (organization_id, id) ON DELETE RESTRICT,
  UNIQUE (organization_id, id),
  CHECK (expires_at > requested_at),
  CHECK (status <> 'approved' OR (decided_at IS NOT NULL AND decided_by IS NOT NULL))
);
CREATE INDEX idx_approvals_pending ON approvals (organization_id, expires_at) WHERE status = 'pending';
CREATE INDEX idx_approvals_release ON approvals (release_id, requested_at DESC);
CREATE UNIQUE INDEX uq_approvals_one_pending_per_stage ON approvals (stage_id) WHERE status = 'pending' AND kind = 'stage_advance';

CREATE TABLE release_decisions (
  id                uuid PRIMARY KEY,
  organization_id   uuid NOT NULL,
  release_id        uuid NOT NULL,
  stage_id          uuid NOT NULL,
  window_start      timestamptz NOT NULL,
  window_end        timestamptz NOT NULL,
  result            text NOT NULL CHECK (result IN ('pass','block','unknown')),
  checks            jsonb NOT NULL,
  sample_count      integer NOT NULL,
  sufficient        boolean NOT NULL,
  policy_snapshot_hash text NOT NULL,
  telemetry_source  text NOT NULL CHECK (telemetry_source IN ('application','synthetic','mixed')),
  evaluator_version text NOT NULL,
  inputs_hash       text NOT NULL,
  evaluated_at      timestamptz NOT NULL DEFAULT now(),
  FOREIGN KEY (organization_id, release_id) REFERENCES releases (organization_id, id) ON DELETE CASCADE,
  FOREIGN KEY (organization_id, stage_id) REFERENCES rollout_stages (organization_id, id) ON DELETE CASCADE,
  UNIQUE (release_id, stage_id, window_start, inputs_hash)
);
CREATE INDEX idx_decisions_release ON release_decisions (release_id, evaluated_at DESC);
CREATE INDEX idx_decisions_result ON release_decisions (organization_id, result, evaluated_at DESC);

CREATE TABLE notification_attempts (
  id              uuid PRIMARY KEY,
  organization_id uuid NOT NULL,
  approval_id     uuid REFERENCES approvals(id) ON DELETE CASCADE,
  template        text NOT NULL,
  recipient_hash  text NOT NULL,
  status          text NOT NULL CHECK (status IN ('queued','sent','failed','suppressed')),
  provider_id     text,
  error           text,
  attempted_at    timestamptz NOT NULL DEFAULT now(),
  UNIQUE (approval_id, template, recipient_hash)
);

CREATE TABLE audit_logs (
  id              uuid PRIMARY KEY,
  organization_id uuid NOT NULL REFERENCES organizations(id) ON DELETE RESTRICT,
  occurred_at     timestamptz NOT NULL DEFAULT now(),
  actor_type      text NOT NULL CHECK (actor_type IN ('user','system','integration','worker')),
  actor_id        uuid,
  actor_label     text,
  action          text NOT NULL CHECK (length(action) <= 80),
  subject_type    text NOT NULL CHECK (subject_type IN
                    ('organization','member','project','integration','release','stage','approval',
                     'decision','incident','apikey','telemetry_key','system')),
  subject_id      uuid,
  release_id      uuid,
  result          text NOT NULL CHECK (result IN ('success','failure','denied')),
  before          jsonb,
  after           jsonb,
  correlation_id  uuid,
  request_id      text,
  ip_hash         text,
  user_agent      text,
  CONSTRAINT ck_audit_actor CHECK (actor_type = 'system' OR actor_id IS NOT NULL OR actor_type IN ('integration','worker'))
);
CREATE INDEX idx_audit_org_time ON audit_logs (organization_id, occurred_at DESC, id DESC);
CREATE INDEX idx_audit_release ON audit_logs (release_id, occurred_at DESC);
CREATE INDEX idx_audit_actor ON audit_logs (organization_id, actor_id, occurred_at DESC);
CREATE INDEX idx_audit_action ON audit_logs (organization_id, action, occurred_at DESC);
CREATE INDEX idx_audit_subject ON audit_logs (organization_id, subject_type, subject_id);

CREATE OR REPLACE FUNCTION audit_immutable() RETURNS trigger AS $$
BEGIN RAISE EXCEPTION 'audit_logs is append-only'; END $$ LANGUAGE plpgsql;
CREATE TRIGGER trg_audit_no_update BEFORE UPDATE OR DELETE ON audit_logs FOR EACH ROW EXECUTE FUNCTION audit_immutable();

CREATE TABLE outbox_events (
  id              uuid PRIMARY KEY,
  event_type      text NOT NULL,
  schema_version  smallint NOT NULL DEFAULT 1,
  aggregate_type  text NOT NULL CHECK (aggregate_type IN ('organization','project','release','stage','approval','integration','incident')),
  aggregate_id    uuid NOT NULL,
  organization_id uuid NOT NULL REFERENCES organizations(id) ON DELETE RESTRICT,
  payload         jsonb NOT NULL CHECK (pg_column_size(payload) <= 70000),
  headers         jsonb NOT NULL DEFAULT '{}'::jsonb,
  correlation_id  uuid NOT NULL,
  causation_id    uuid,
  created_at      timestamptz NOT NULL DEFAULT now(),
  available_at    timestamptz NOT NULL DEFAULT now(),
  attempts        smallint NOT NULL DEFAULT 0,
  last_error      text,
  claimed_by      text,
  claimed_until   timestamptz,
  dispatched_at   timestamptz
);
CREATE INDEX idx_outbox_pending ON outbox_events (available_at) WHERE dispatched_at IS NULL;
CREATE INDEX idx_outbox_aggregate ON outbox_events (aggregate_type, aggregate_id, created_at);
CREATE INDEX idx_outbox_type_time ON outbox_events (event_type, created_at DESC);

CREATE TABLE outbox_dead_letters (
  id                uuid PRIMARY KEY,
  original_event_id uuid NOT NULL,
  event_type        text NOT NULL,
  organization_id   uuid NOT NULL,
  payload           jsonb NOT NULL,
  attempts          smallint NOT NULL,
  last_error        text NOT NULL,
  moved_at          timestamptz NOT NULL DEFAULT now(),
  replayed_at       timestamptz,
  replay_count      smallint NOT NULL DEFAULT 0
);
CREATE INDEX idx_dead_letters_time ON outbox_dead_letters (moved_at DESC);

CREATE TABLE background_jobs (
  id              uuid PRIMARY KEY,
  organization_id uuid NOT NULL,
  job_type        text NOT NULL CHECK (job_type IN
                    ('send_email','expire_approvals','reconcile_drift','repair_operations',
                     'retry_dead_letters','prune_retention','close_stale_windows',
                     'warm_services','enrich_change','generate_autopsy','export_audit')),
  dedupe_key      text NOT NULL,
  payload         jsonb NOT NULL,
  priority        smallint NOT NULL DEFAULT 100 CHECK (priority BETWEEN 1 AND 999),
  run_at          timestamptz NOT NULL DEFAULT now(),
  attempts        smallint NOT NULL DEFAULT 0,
  max_attempts    smallint NOT NULL DEFAULT 5 CHECK (max_attempts BETWEEN 1 AND 20),
  status          text NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','running','completed','failed','skipped')),
  locked_by       text,
  locked_until    timestamptz,
  last_error      text,
  created_at      timestamptz NOT NULL DEFAULT now(),
  completed_at    timestamptz,
  UNIQUE (job_type, dedupe_key)
);
CREATE INDEX idx_jobs_claimable ON background_jobs (priority, run_at) WHERE status = 'pending';
CREATE INDEX idx_jobs_stale_lock ON background_jobs (locked_until) WHERE status = 'running';
CREATE INDEX idx_jobs_org_type ON background_jobs (organization_id, job_type, created_at DESC);

CREATE TABLE idempotency_keys (
  organization_id uuid NOT NULL,
  endpoint text NOT NULL,
  key text NOT NULL,
  request_hash text NOT NULL,
  response_status smallint,
  response_body jsonb,
  created_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (organization_id, endpoint, key)
);

CREATE TABLE integration_drift (
  id              uuid PRIMARY KEY,
  organization_id uuid NOT NULL,
  project_id      uuid NOT NULL,
  release_id      uuid,
  integration_id  uuid NOT NULL,
  class           text NOT NULL CHECK (class IN ('exposure_changed','feature_disabled','segment_deleted','cosmetic')),
  desired_state   jsonb NOT NULL,
  observed_state  jsonb NOT NULL,
  detected_at     timestamptz NOT NULL DEFAULT now(),
  resolved_at     timestamptz,
  resolution      text CHECK (resolution IN ('restored_by_system','fixed_by_user','accepted')),
  FOREIGN KEY (organization_id, integration_id) REFERENCES integrations (organization_id, id),
  UNIQUE (release_id, detected_at, class)
);
CREATE INDEX idx_drift_open ON integration_drift (organization_id, detected_at DESC) WHERE resolved_at IS NULL;

