use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Project {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Environment {
    pub id: i64,
    pub name: String,
    pub api_key: String,
    pub project: i64,
    /// v2 environments reject direct featurestate writes; overrides go through versions.
    #[serde(default)]
    pub use_v2_feature_versioning: bool,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Feature {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub default_enabled: bool,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct FeatureState {
    pub id: i64,
    pub feature: i64,
    pub environment: i64,
    pub enabled: bool,
    #[serde(default)]
    pub feature_segment: Option<Value>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SegmentView {
    pub id: i64,
    pub name: String,
    pub project: i64,
    /// Full rule tree exactly as read (ids included), reused verbatim for updates.
    pub rules: Value,
    /// Value of the single `PERCENTAGE_SPLIT` condition, when exactly one exists.
    pub percentage: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteOutcome {
    pub desired: u8,
    pub observed: u8,
    /// True when the provider already held the desired value and no write was sent.
    pub no_op: bool,
    /// Always true for `Ok`: the value was confirmed by a separate read.
    pub verified: bool,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Page<T> {
    pub results: Vec<T>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct RawSegment {
    pub id: i64,
    pub name: String,
    pub project: i64,
    pub rules: Value,
}

pub(crate) fn count_splits(node: &Value) -> usize {
    match node {
        Value::Array(items) => items.iter().map(count_splits).sum(),
        Value::Object(map) => {
            if map.get("operator").and_then(Value::as_str) == Some("PERCENTAGE_SPLIT") {
                1
            } else {
                map.values().map(count_splits).sum()
            }
        }
        _ => 0,
    }
}

pub(crate) fn find_split_value(node: &Value) -> Option<&Value> {
    match node {
        Value::Array(items) => items.iter().find_map(find_split_value),
        Value::Object(map) => {
            if map.get("operator").and_then(Value::as_str) == Some("PERCENTAGE_SPLIT") {
                map.get("value")
            } else {
                map.values().find_map(find_split_value)
            }
        }
        _ => None,
    }
}

/// Sets the value of the only `PERCENTAGE_SPLIT` condition. Returns false unless exactly one exists.
pub(crate) fn set_split_value(node: &mut Value, pct: u8) -> bool {
    if count_splits(node) != 1 {
        return false;
    }
    fn walk(node: &mut Value, pct: u8) {
        match node {
            Value::Array(items) => items.iter_mut().for_each(|v| walk(v, pct)),
            Value::Object(map) => {
                if map.get("operator").and_then(Value::as_str) == Some("PERCENTAGE_SPLIT") {
                    map.insert("value".into(), Value::String(pct.to_string()));
                } else {
                    map.values_mut().for_each(|v| walk(v, pct));
                }
            }
            _ => {}
        }
    }
    walk(node, pct);
    true
}

/// What `provision` found or created, each confirmed by a read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProvisionReport {
    pub feature_id: i64,
    pub feature_created: bool,
    pub segment_id: i64,
    pub segment_created: bool,
    pub override_created: bool,
    /// Read back: an enabled segment override exists for the feature in the environment.
    pub override_enabled: bool,
    pub segment_percentage: Option<u8>,
}
