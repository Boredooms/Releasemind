-- AI-assisted code changes (ADR-028): metered like insights.
ALTER TABLE ai_usage DROP CONSTRAINT IF EXISTS ai_usage_purpose_check;
ALTER TABLE ai_usage ADD CONSTRAINT ai_usage_purpose_check CHECK (purpose IN ('release_insight','usage_overview','code_change'));