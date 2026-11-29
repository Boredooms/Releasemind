CREATE TABLE telemetry_events (
  event_id        uuid NOT NULL,
  organization_id uuid NOT NULL,
  project_id      uuid NOT NULL,
  release_id      uuid,
  stage_id        uuid,
  event_type      text NOT NULL CHECK (length(event_type) <= 64),
  identity_hash   text,
  variant         text CHECK (variant IN ('control','treatment','none')),
  feature_key     text,
  latency_ms      integer CHECK (latency_ms BETWEEN 0 AND 600000),
  success         boolean NOT NULL,
  source          text NOT NULL DEFAULT 'application' CHECK (source IN ('application','synthetic','integration')),
  attributes      jsonb,
  occurred_at     timestamptz NOT NULL,
  received_at     timestamptz NOT NULL DEFAULT now(),
  unattributed    boolean NOT NULL DEFAULT false,
  PRIMARY KEY (occurred_at, event_id)
) PARTITION BY RANGE (occurred_at);
CREATE TABLE telemetry_events_default PARTITION OF telemetry_events DEFAULT;
CREATE INDEX idx_te_release_time ON telemetry_events (organization_id, release_id, occurred_at DESC);
CREATE INDEX idx_te_type_time ON telemetry_events (organization_id, event_type, occurred_at DESC);

CREATE TABLE telemetry_event_ids (
  event_id uuid PRIMARY KEY,
  occurred_at timestamptz NOT NULL
);

CREATE TABLE telemetry_windows (
  id                    uuid PRIMARY KEY,
  organization_id       uuid NOT NULL,
  release_id            uuid NOT NULL,
  stage_id              uuid NOT NULL,
  window_start          timestamptz NOT NULL,
  window_end            timestamptz NOT NULL,
  count_total           integer NOT NULL DEFAULT 0,
  count_success         integer NOT NULL DEFAULT 0,
  treatment_count       integer NOT NULL DEFAULT 0,
  control_count         integer NOT NULL DEFAULT 0,
  error_rate            numeric(6,4),
  payment_failure_rate  numeric(6,4),
  p50_latency_ms        integer,
  p95_latency_ms        integer,
  p99_latency_ms        integer,
  unique_identities     integer,
  sufficient            boolean NOT NULL DEFAULT false,
  decision              text CHECK (decision IN ('pass','block','unknown')),
  source                text NOT NULL DEFAULT 'application' CHECK (source IN ('application','synthetic','mixed')),
  computed_at           timestamptz NOT NULL DEFAULT now(),
  FOREIGN KEY (organization_id, release_id) REFERENCES releases (organization_id, id) ON DELETE CASCADE,
  FOREIGN KEY (organization_id, stage_id) REFERENCES rollout_stages (organization_id, id) ON DELETE CASCADE,
  UNIQUE (release_id, stage_id, window_start),
  CHECK (window_end > window_start)
);
CREATE INDEX idx_tw_release ON telemetry_windows (release_id, window_start DESC);
CREATE INDEX idx_tw_undecided ON telemetry_windows (release_id) WHERE decision IS NULL;

CREATE TABLE incidents (
  id              uuid PRIMARY KEY,
  organization_id uuid NOT NULL REFERENCES organizations(id) ON DELETE RESTRICT,
  project_id      uuid NOT NULL,
  release_id      uuid,
  title           text NOT NULL CHECK (length(title) BETWEEN 3 AND 200),
  severity        text NOT NULL CHECK (severity IN ('minor','major','critical')),
  status          text NOT NULL DEFAULT 'open' CHECK (status IN ('open','investigating','mitigated','resolved')),
  trigger         text NOT NULL CHECK (trigger IN ('guardrail_block','verification_failure','drift','manual')),
  trigger_check   text,
  observed_value  numeric(10,4),
  threshold_value numeric(10,4),
  exposure_at_trigger smallint,
  summary         text CHECK (length(summary) <= 4000),
  resolution_summary text CHECK (length(resolution_summary) <= 4000),
  opened_at       timestamptz NOT NULL DEFAULT now(),
  resolved_at     timestamptz,
  opened_by       uuid REFERENCES users(id),
  FOREIGN KEY (organization_id, project_id) REFERENCES projects (organization_id, id) ON DELETE RESTRICT,
  FOREIGN KEY (organization_id, release_id) REFERENCES releases (organization_id, id) ON DELETE SET NULL (release_id),
  UNIQUE (organization_id, id),
  CHECK (status <> 'resolved' OR resolution_summary IS NOT NULL)
);
CREATE INDEX idx_incidents_open ON incidents (organization_id, opened_at DESC) WHERE status IN ('open','investigating','mitigated');
CREATE INDEX idx_incidents_release ON incidents (release_id, opened_at DESC);
CREATE UNIQUE INDEX uq_incidents_open_per_check ON incidents (release_id, trigger_check)
  WHERE status IN ('open','investigating','mitigated') AND release_id IS NOT NULL AND trigger_check IS NOT NULL;

CREATE TABLE autopsy_reports (
  id              uuid PRIMARY KEY,
  organization_id uuid NOT NULL,
  release_id      uuid NOT NULL,
  incident_id     uuid,
  generated_at    timestamptz NOT NULL DEFAULT now(),
  generated_by    uuid REFERENCES users(id),
  report          jsonb NOT NULL,
  notes           text CHECK (length(notes) <= 10000),
  telemetry_expired boolean NOT NULL DEFAULT false,
  version         integer NOT NULL DEFAULT 1,
  FOREIGN KEY (organization_id, release_id) REFERENCES releases (organization_id, id) ON DELETE CASCADE,
  FOREIGN KEY (organization_id, incident_id) REFERENCES incidents (organization_id, id) ON DELETE SET NULL (incident_id),
  UNIQUE (release_id, version)
);
CREATE INDEX idx_autopsy_release ON autopsy_reports (release_id, version DESC);