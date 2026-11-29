# Incidents and Autopsy Schema

## Purpose

Define incident records linked to releases and the generated autopsy reports.

## Scope

`incidents`, `autopsy_reports`.

## incidents

```sql
CREATE TABLE incidents (
  id              uuid PRIMARY KEY,
  organization_id uuid NOT NULL REFERENCES organizations(id) ON DELETE RESTRICT,
  project_id      uuid NOT NULL,
  release_id      uuid REFERENCES releases(id) ON DELETE SET NULL,
  title           text NOT NULL CHECK (length(title) BETWEEN 3 AND 200),
  severity        text NOT NULL CHECK (severity IN ('minor','major','critical')),
  status          text NOT NULL DEFAULT 'open'
                    CHECK (status IN ('open','investigating','mitigated','resolved')),
  trigger         text NOT NULL CHECK (trigger IN ('guardrail_block','verification_failure','drift','manual')),
  trigger_check   text,             -- e.g. 'payment_failure_rate'
  observed_value  numeric(10,4),
  threshold_value numeric(10,4),
  exposure_at_trigger smallint,
  summary         text CHECK (length(summary) <= 4000),
  resolution_summary text CHECK (length(resolution_summary) <= 4000),
  opened_at       timestamptz NOT NULL DEFAULT now(),
  resolved_at     timestamptz,
  opened_by       uuid REFERENCES users(id),
  FOREIGN KEY (organization_id, project_id)
    REFERENCES projects (organization_id, id) ON DELETE RESTRICT,
  CHECK (status <> 'resolved' OR resolution_summary IS NOT NULL)
);
CREATE INDEX idx_incidents_open ON incidents (organization_id, opened_at DESC)
  WHERE status IN ('open','investigating','mitigated');
CREATE INDEX idx_incidents_release ON incidents (release_id, opened_at DESC);
```

## autopsy_reports

```sql
CREATE TABLE autopsy_reports (
  id              uuid PRIMARY KEY,
  organization_id uuid NOT NULL,
  release_id      uuid NOT NULL REFERENCES releases(id) ON DELETE CASCADE,
  incident_id     uuid REFERENCES incidents(id) ON DELETE SET NULL,
  generated_at    timestamptz NOT NULL DEFAULT now(),
  generated_by    uuid REFERENCES users(id),   -- null = system
  report          jsonb NOT NULL,              -- structured sections
  notes           text CHECK (length(notes) <= 10000),
  telemetry_expired boolean NOT NULL DEFAULT false,
  version         integer NOT NULL DEFAULT 1,
  UNIQUE (release_id, version)
);
CREATE INDEX idx_autopsy_release ON autopsy_reports (release_id, version DESC);
```

Report structure (JSON):

```json
{ "summary": ["..."],
  "timeline_ref": "release_timeline",
  "metrics": { "windows": 12, "worst_error_rate": 2.4, "p95_max": 620 },
  "decisions": [ { "window_start": "...", "result": "block" } ],
  "approvals": [ { "kind": "stage_advance", "status": "approved", "decided_by": "user_…" } ],
  "operations": [ { "type": "apply_percentage", "status": "applied", "verified_at": "..." } ],
  "gaps": [ "telemetry missing 11:40-11:45" ] }
```

## Access patterns

| Query | Index |
| --- | --- |
| Open incidents | `idx_incidents_open` |
| Incidents for a release | `idx_incidents_release` |
| Latest autopsy | `idx_autopsy_release` |

## Retention

- `incidents`: 36 months (compliance useful), then archived count only.
- `autopsy_reports`: retained with the release; regenerated reports increment `version` rather than updating.

## Security considerations

- Incident summaries are free text and may contain customer names; tenant-scoped and excluded from logs.
- `resolution_summary` is required before status `resolved` (CHECK).
- Autopsy generation reads only data the requesting user can already see; permission `audit:read`.

## Testing considerations

- Resolving without a summary fails at the DB level.
- Autopsy on a release with expired telemetry sets `telemetry_expired = true` and lists gaps.
- Regeneration creates a new version, never overwrites.

## Acceptance criteria

- Every guardrail `BLOCK` that pauses a release creates exactly one incident (dedupe on `(release_id, trigger_check, opened_at)` bucket).
- Autopsy content matches stored decisions and operations.
- Incident deletion is not supported.

## Related documents

- [release-correlation](../08-release-management/release-correlation.md)
- [incident-response](../09-observability/incident-response.md)
