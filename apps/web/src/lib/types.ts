export type ReleaseStatus =
  | 'draft' | 'analyzing' | 'ready' | 'running' | 'awaiting_approval' | 'paused'
  | 'rolling_back' | 'rolled_back' | 'completed' | 'cancelled' | 'failed'

export type StageStatus =
  | 'pending' | 'proposed' | 'awaiting_approval' | 'authorized' | 'applying'
  | 'active' | 'paused' | 'rolled_back' | 'failed' | 'skipped'

export type DecisionResult = 'pass' | 'block' | 'unknown'

export interface Org { id: string; name: string; slug: string; role: string; permissions: string[] }
export interface Me {
  user: { id: string; email: string; name: string | null }
  organizations: Org[]
  active_organization_id: string | null
}
export interface Project {
  id: string; name: string; slug: string; description: string | null
  repository_full_name: string | null; default_environment: string; created_at: string
}
export interface Stage { id: string; position: number; percentage: number; status: StageStatus; requires_approval: boolean; window_closes_at: string | null }
export interface ReleaseSummary {
  id: string; project_id: string; name: string; environment: string; status: ReleaseStatus
  risk_level: string | null; current_percentage: number | null; target_percentage: number | null
  version: number; created_at: string; started_at: string | null; completed_at: string | null
}
export interface Release extends ReleaseSummary {
  stages: Stage[]
  current_stage_id: string | null
  flags: { feature_key: string; segment_key: string | null; environment: string }[]
  policy_snapshot: Record<string, number | boolean | string>
  policy_snapshot_hash: string
  window_seconds: number
  kill_switch_active: boolean
  available_actions: string[]
}
export interface Approval {
  id: string; release_id: string; release_name: string; stage_id: string | null; kind: string
  from_percentage: number | null; to_percentage: number | null
  status: 'pending' | 'approved' | 'rejected' | 'expired' | 'cancelled'
  requested_by: string; requested_at: string; expires_at: string
  decided_by: string | null; decided_at: string | null; reason: string | null
}
export interface Check { name: string; observed: number | null; threshold: number; comparator: string; passed: boolean | null }
export interface Decision {
  id: string; release_id: string; release_name: string; stage_id: string
  window_start: string; window_end: string; result: DecisionResult
  checks: Check[]; sample_count: number; sufficient: boolean; telemetry_source: string
  evaluator_version: string; evaluated_at: string
}
export interface Incident {
  id: string; release_id: string | null; title: string; severity: 'minor' | 'major' | 'critical'
  status: 'open' | 'investigating' | 'mitigated' | 'resolved'; trigger: string; trigger_check: string | null
  observed_value: number | null; threshold_value: number | null; exposure_at_trigger: number | null
  summary: string | null; opened_at: string; resolved_at: string | null
}
export interface AuditEntry {
  id: string; occurred_at: string; actor_type: string; actor_id: string | null; actor_label: string | null
  action: string; subject_type: string; subject_id: string | null; release_id: string | null; result: string
}
export interface Integration {
  id: string; project_id: string | null; provider: 'flagsmith' | 'github'; status: string
  external_account: string | null; external_project_id: string | null; external_environment: string | null
  credential_prefix: string | null; last_checked_at: string | null; last_error_class: string | null
}
export interface Dashboard {
  active_releases: number; pending_approvals: number; open_incidents: number
  blocked_decisions_24h: number; unknown_decisions_24h: number; projects: number; outbox_pending: number
}
export interface TimelineEntry { id: string; occurred_at: string; actor_type: string; actor_label: string | null; action: string; before: unknown; after: unknown }