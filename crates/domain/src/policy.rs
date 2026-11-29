//! Release policy snapshot and ladder validation (docs/06-database/release-policies-schema.md).
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PolicySnapshot {
    pub max_payment_failure_rate: f64,
    pub max_error_rate: f64,
    pub max_p95_latency_ms: u32,
    pub minimum_sample_count: u32,
    pub approval_required_for_every_stage: bool,
    pub approval_ttl_seconds: u32,
    pub auto_advance: bool,
    pub rollback_mode: String,
    pub rollback_requires_approval: bool,
    pub auto_rollback_on_block: bool,
    pub kill_switch_enabled: bool,
}

impl Default for PolicySnapshot {
    /// Canonical thresholds: 1.5 / 2.0 / 500 ms / 100 samples, approval TTL 86 400 s.
    fn default() -> Self {
        Self {
            max_payment_failure_rate: 1.5,
            max_error_rate: 2.0,
            max_p95_latency_ms: 500,
            minimum_sample_count: 100,
            approval_required_for_every_stage: true,
            approval_ttl_seconds: 86_400,
            auto_advance: false,
            rollback_mode: "previous_percentage".into(),
            rollback_requires_approval: true,
            auto_rollback_on_block: false,
            kill_switch_enabled: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyViolation {
    pub field: &'static str,
    pub issue: &'static str,
}

impl PolicySnapshot {
    /// Returns every violated rule; empty means valid. Error code at the API: `policy.invalid_threshold`.
    pub fn validate(&self) -> Vec<PolicyViolation> {
        let mut v = Vec::new();
        let mut bad = |field, issue| v.push(PolicyViolation { field, issue });
        if !(0.0..=100.0).contains(&self.max_payment_failure_rate) {
            bad("max_payment_failure_rate", "must be within 0..=100");
        }
        if !(0.0..=100.0).contains(&self.max_error_rate) {
            bad("max_error_rate", "must be within 0..=100");
        }
        if !(1..=600_000).contains(&self.max_p95_latency_ms) {
            bad("max_p95_latency_ms", "must be within 1..=600000");
        }
        if self.minimum_sample_count > 1_000_000 {
            bad("minimum_sample_count", "must be at most 1000000");
        }
        if !(300..=604_800).contains(&self.approval_ttl_seconds) {
            bad("approval_ttl_seconds", "must be within 300..=604800");
        }
        if !matches!(
            self.rollback_mode.as_str(),
            "previous_percentage" | "disable_feature"
        ) {
            bad("rollback_mode", "unknown mode");
        }
        if self.auto_advance && self.approval_required_for_every_stage {
            bad(
                "auto_advance",
                "requires approval_required_for_every_stage = false",
            );
        }
        if self.auto_advance && !self.kill_switch_enabled {
            bad(
                "auto_advance",
                "forbidden while kill_switch_enabled = false",
            );
        }
        if self.auto_rollback_on_block && self.rollback_requires_approval {
            bad(
                "auto_rollback_on_block",
                "requires rollback_requires_approval = false",
            );
        }
        v
    }

    /// True when `self` is at least as strict as `other` on every numeric threshold.
    /// Thresholds may never loosen after a release starts.
    pub fn is_at_least_as_strict_as(&self, other: &PolicySnapshot) -> bool {
        self.max_payment_failure_rate <= other.max_payment_failure_rate
            && self.max_error_rate <= other.max_error_rate
            && self.max_p95_latency_ms <= other.max_p95_latency_ms
            && self.minimum_sample_count >= other.minimum_sample_count
    }
}

/// Stage ladder rules: ascending, 1..=100, terminal 100, at most 8 stages.
pub fn validate_stages(ladder: &[u8]) -> Result<(), &'static str> {
    if ladder.is_empty() || ladder.len() > 8 {
        return Err("between 1 and 8 stages required");
    }
    if ladder.windows(2).any(|w| w[0] >= w[1]) {
        return Err("percentages must be strictly ascending");
    }
    if ladder.first().copied().unwrap_or(0) == 0 {
        return Err("percentages must be at least 1");
    }
    if ladder.last() != Some(&100) {
        return Err("terminal stage must be 100");
    }
    Ok(())
}

pub const DEFAULT_LADDER: [u8; 6] = [1, 5, 10, 25, 50, 100];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_policy_is_canonical_and_valid() {
        let p = PolicySnapshot::default();
        assert_eq!(
            (
                p.max_payment_failure_rate,
                p.max_error_rate,
                p.max_p95_latency_ms,
                p.minimum_sample_count
            ),
            (1.5, 2.0, 500, 100)
        );
        assert_eq!(p.approval_ttl_seconds, 86_400);
        assert!(!p.auto_advance);
        assert!(p.validate().is_empty());
    }

    #[test]
    fn cross_field_rules() {
        let p = PolicySnapshot {
            auto_advance: true,
            ..Default::default()
        };
        assert!(p.validate().iter().any(|v| v.field == "auto_advance"));
        let p = PolicySnapshot {
            auto_rollback_on_block: true,
            ..Default::default()
        };
        assert!(p
            .validate()
            .iter()
            .any(|v| v.field == "auto_rollback_on_block"));
        let p = PolicySnapshot {
            max_error_rate: 120.0,
            ..Default::default()
        };
        assert_eq!(p.validate().len(), 1);
    }

    #[test]
    fn loosening_is_detected() {
        let base = PolicySnapshot::default();
        assert!(base.is_at_least_as_strict_as(&base));
        assert!(!PolicySnapshot {
            max_error_rate: 2.5,
            ..base.clone()
        }
        .is_at_least_as_strict_as(&base));
        assert!(!PolicySnapshot {
            minimum_sample_count: 50,
            ..base.clone()
        }
        .is_at_least_as_strict_as(&base));
        assert!(PolicySnapshot {
            max_p95_latency_ms: 400,
            ..base.clone()
        }
        .is_at_least_as_strict_as(&base));
    }

    #[test]
    fn ladders() {
        assert!(validate_stages(&DEFAULT_LADDER).is_ok());
        assert!(validate_stages(&[5, 1, 100]).is_err());
        assert!(validate_stages(&[1, 5, 50]).is_err());
        assert!(validate_stages(&[]).is_err());
        assert!(validate_stages(&[1, 2, 3, 4, 5, 6, 7, 8, 100]).is_err());
    }
}
