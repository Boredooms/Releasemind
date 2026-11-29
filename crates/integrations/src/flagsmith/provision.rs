//! Idempotent provisioning of the objects a rollout needs: feature, percentage-split segment and the
//! segment override that turns the feature on for that segment. Every step is followed by a read.
//!
//! Verified live 2026-11-29 (docs/07-integrations/flagsmith-verification.md): environments with v2 versioning
//! reject `POST /features/featurestates/` and need `versions` -> `featurestates` -> `publish`.

use super::client::FlagsmithClient;
use super::error::ProviderError;
use super::types::*;
use reqwest::Method;
use serde_json::{json, Value};

fn id_of(v: &Value) -> Option<i64> {
    match v {
        Value::Number(n) => n.as_i64(),
        Value::Object(o) => o.get("id").and_then(Value::as_i64),
        _ => None,
    }
}

fn results(v: &Value) -> Vec<Value> {
    match v {
        Value::Array(a) => a.clone(),
        Value::Object(o) => o
            .get("results")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default(),
        _ => vec![],
    }
}

impl FlagsmithClient {
    pub async fn ensure_feature(
        &self,
        project_id: i64,
        name: &str,
    ) -> Result<(Feature, bool), ProviderError> {
        if let Some(f) = self
            .list_features(project_id)
            .await?
            .into_iter()
            .find(|f| f.name == name)
        {
            return Ok((f, false));
        }
        let created = self
            .raw(
                Method::POST,
                &format!("/projects/{project_id}/features/"),
                Some(&json!({ "name": name, "description": "Managed by ReleaseMind", "default_enabled": false, "initial_value": null, "type": "STANDARD" })),
            )
            .await?;
        let f: Feature = serde_json::from_value(created)
            .map_err(|e| ProviderError::InvalidResponse(e.to_string()))?;
        Ok((f, true))
    }

    /// A segment holding exactly one `PERCENTAGE_SPLIT` condition (`property: null`, string value).
    pub async fn ensure_segment(
        &self,
        project_id: i64,
        name: &str,
        initial_percentage: u8,
    ) -> Result<(SegmentView, bool), ProviderError> {
        if let Some(s) = self
            .list_segments(project_id)
            .await?
            .into_iter()
            .find(|s| s.name == name)
        {
            return Ok((s, false));
        }
        let rule = json!({ "type": "ALL", "rules": [{ "type": "ANY", "rules": [],
            "conditions": [{ "operator": "PERCENTAGE_SPLIT", "property": null, "value": initial_percentage.to_string() }] }], "conditions": [] });
        self.raw(
            Method::POST,
            &format!("/projects/{project_id}/segments/"),
            Some(&json!({ "name": name, "project": project_id, "description": "Managed by ReleaseMind", "rules": [rule] })),
        )
        .await?;
        let seg = self
            .list_segments(project_id)
            .await?
            .into_iter()
            .find(|s| s.name == name)
            .ok_or(ProviderError::NotFound)?;
        Ok((seg, true))
    }

    async fn override_enabled(
        &self,
        environment_id: i64,
        feature_id: i64,
        segment_id: i64,
    ) -> Result<bool, ProviderError> {
        let segs = self
            .raw(
                Method::GET,
                &format!(
                    "/features/feature-segments/?feature={feature_id}&environment={environment_id}"
                ),
                None,
            )
            .await?;
        let fseg_ids: Vec<i64> = results(&segs)
            .iter()
            .filter(|s| s.get("segment").and_then(Value::as_i64) == Some(segment_id))
            .filter_map(|s| s.get("id").and_then(Value::as_i64))
            .collect();
        if fseg_ids.is_empty() {
            return Ok(false);
        }
        let states = self
            .raw(
                Method::GET,
                &format!(
                    "/features/featurestates/?environment={environment_id}&feature={feature_id}"
                ),
                None,
            )
            .await?;
        Ok(results(&states).iter().any(|st| {
            st.get("feature_segment")
                .and_then(id_of)
                .is_some_and(|id| fseg_ids.contains(&id))
                && st.get("enabled").and_then(Value::as_bool) == Some(true)
        }))
    }

    /// Creates the enabled segment override if it is missing. Returns whether it had to be created.
    pub async fn ensure_override(
        &self,
        environment: &Environment,
        feature_id: i64,
        segment_id: i64,
    ) -> Result<bool, ProviderError> {
        let env_id = environment.id;
        if self
            .override_enabled(env_id, feature_id, segment_id)
            .await?
        {
            return Ok(false);
        }
        let value = json!({ "type": "unicode", "string_value": null });
        if environment.use_v2_feature_versioning {
            let ver = self
                .raw(
                    Method::POST,
                    &format!("/environments/{env_id}/features/{feature_id}/versions/"),
                    Some(&json!({})),
                )
                .await?;
            let uuid = ver
                .get("uuid")
                .and_then(Value::as_str)
                .ok_or_else(|| ProviderError::InvalidResponse("version has no uuid".into()))?
                .to_string();
            self.raw(
                Method::POST,
                &format!("/environments/{env_id}/features/{feature_id}/versions/{uuid}/featurestates/"),
                Some(&json!({ "feature": feature_id, "environment": env_id, "feature_segment": { "segment": segment_id, "priority": 0 }, "enabled": true, "feature_state_value": value })),
            )
            .await?;
            self.raw(
                Method::POST,
                &format!("/environments/{env_id}/features/{feature_id}/versions/{uuid}/publish/"),
                Some(&json!({})),
            )
            .await?;
        } else {
            let existing = self
                .raw(
                    Method::GET,
                    &format!(
                        "/features/feature-segments/?feature={feature_id}&environment={env_id}"
                    ),
                    None,
                )
                .await?;
            let fseg = match results(&existing)
                .iter()
                .find(|s| s.get("segment").and_then(Value::as_i64) == Some(segment_id))
                .and_then(|s| s.get("id").and_then(Value::as_i64))
            {
                Some(id) => id,
                None => {
                    let c = self.raw(Method::POST, "/features/feature-segments/", Some(&json!({ "feature": feature_id, "segment": segment_id, "environment": env_id, "priority": 0 }))).await?;
                    c.get("id").and_then(Value::as_i64).ok_or_else(|| {
                        ProviderError::InvalidResponse("feature-segment has no id".into())
                    })?
                }
            };
            self.raw(Method::POST, "/features/featurestates/", Some(&json!({ "feature": feature_id, "environment": env_id, "feature_segment": fseg, "enabled": true, "feature_state_value": value }))).await?;
        }
        Ok(true)
    }

    /// Feature + segment + override, each confirmed by a read-back before the report says so.
    pub async fn provision(
        &self,
        project_id: i64,
        environment: &Environment,
        feature: &str,
        segment: &str,
        initial_percentage: u8,
    ) -> Result<ProvisionReport, ProviderError> {
        let (f, feature_created) = self.ensure_feature(project_id, feature).await?;
        let (s, segment_created) = self
            .ensure_segment(project_id, segment, initial_percentage)
            .await?;
        let override_created = self.ensure_override(environment, f.id, s.id).await?;
        let override_enabled = self.override_enabled(environment.id, f.id, s.id).await?;
        if !override_enabled {
            return Err(ProviderError::VerificationMismatch {
                desired: initial_percentage,
                observed: None,
            });
        }
        let seg = self.read_segment(project_id, s.id).await?;
        Ok(ProvisionReport {
            feature_id: f.id,
            feature_created,
            segment_id: s.id,
            segment_created,
            override_created,
            override_enabled,
            segment_percentage: seg.percentage,
        })
    }
}
