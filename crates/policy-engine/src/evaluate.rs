use crate::metrics::{Source, WindowMetrics};
use serde::Serialize;
use sha2::{Digest, Sha256};

pub const EVALUATOR_VERSION: &str = "1.0.0";

/// Minimum latency samples before a p95 means anything (docs/09-observability/guardrail-metrics.md).
const MIN_LATENCY_SAMPLES: i64 = 20;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thresholds {
    pub max_payment_failure_rate: f64,
    pub max_error_rate: f64,
    pub max_p95_latency_ms: i64,
    pub minimum_sample_count: i64,
}

impl Default for Thresholds {
    /// Canonical defaults: 1.5 / 2.0 / 500 / 100.
    fn default() -> Self {
        Self {
            max_payment_failure_rate: 1.5,
            max_error_rate: 2.0,
            max_p95_latency_ms: 500,
            minimum_sample_count: 100,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Pass,
    Block,
    Unknown,
}

impl Outcome {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Block => "block",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Check {
    pub name: &'static str,
    /// `None` is unknown (metric missing), serialised as JSON null.
    pub observed: Option<f64>,
    pub threshold: f64,
    pub comparator: &'static str,
    pub unit: &'static str,
    /// `None` when `observed` is unknown: neither passed nor failed.
    pub passed: Option<bool>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Decision {
    pub result: Outcome,
    pub reason: &'static str,
    pub checks: Vec<Check>,
    pub inputs_hash: String,
    pub evaluator_version: &'static str,
}

pub struct EvaluationContext<'a> {
    /// `APP_ENV=production`: synthetic and mixed evidence is refused.
    pub production: bool,
    /// The window is older than twice its length at decision time.
    pub stale: bool,
    pub require_fresh_evidence: bool,
    pub policy_snapshot_hash: &'a str,
    /// Check names that gate the stage. Unprotected checks are reported but never decide.
    pub protected_checks: &'a [String],
}

fn lte(name: &'static str, observed: Option<f64>, threshold: f64, unit: &'static str) -> Check {
    Check {
        name,
        observed,
        threshold,
        comparator: "lte",
        unit,
        passed: observed.map(|o| o <= threshold),
    }
}

/// Pure function: no I/O, no clock, no randomness.
pub fn evaluate(m: &WindowMetrics, t: &Thresholds, ctx: &EvaluationContext<'_>) -> Decision {
    let p95 = (m.latency_samples >= MIN_LATENCY_SAMPLES)
        .then_some(m.p95_latency_ms)
        .flatten();
    let count = m.count_total as f64;
    let checks = vec![
        lte(
            "payment_failure_rate",
            m.payment_failure_rate,
            t.max_payment_failure_rate,
            "percent",
        ),
        lte("error_rate", m.error_rate, t.max_error_rate, "percent"),
        lte(
            "p95_latency",
            p95.map(f64::from),
            t.max_p95_latency_ms as f64,
            "ms",
        ),
        Check {
            name: "sample_sufficiency",
            observed: Some(count),
            threshold: t.minimum_sample_count as f64,
            comparator: "gte",
            unit: "count",
            passed: Some(m.count_total >= t.minimum_sample_count),
        },
    ];
    let protected = |name: &str| ctx.protected_checks.iter().any(|p| p == name);

    let (result, reason) = if ctx.production && m.source != Source::Application {
        // Synthetic evidence can never justify a production gate (ADR-019).
        (Outcome::Unknown, "synthetic_in_production")
    } else if m.count_total < t.minimum_sample_count {
        (Outcome::Unknown, "insufficient_samples")
    } else if ctx.stale && ctx.require_fresh_evidence {
        (Outcome::Unknown, "stale_evidence")
    } else if checks
        .iter()
        .any(|c| protected(c.name) && c.passed.is_none())
    {
        (Outcome::Unknown, "metric_missing")
    } else if checks
        .iter()
        .any(|c| protected(c.name) && c.passed == Some(false))
    {
        (Outcome::Block, "threshold_exceeded")
    } else {
        (Outcome::Pass, "all_checks_passed")
    };

    let inputs_hash = hash_inputs(m, p95, ctx.policy_snapshot_hash);
    Decision {
        result,
        reason,
        checks,
        inputs_hash,
        evaluator_version: EVALUATOR_VERSION,
    }
}

fn rounded(v: Option<f64>) -> String {
    v.map_or_else(|| "null".to_string(), |x| format!("{x:.4}"))
}

/// `sha256(policy_hash|pfr|error_rate|p95|count|source|version)`, fixed order and rounding, so an
/// auditor can recompute it from stored inputs.
fn hash_inputs(m: &WindowMetrics, p95: Option<i32>, policy_hash: &str) -> String {
    let material = format!(
        "{}|{}|{}|{}|{}|{}|{}",
        policy_hash,
        rounded(m.payment_failure_rate),
        rounded(m.error_rate),
        p95.map_or_else(|| "null".to_string(), |v| v.to_string()),
        m.count_total,
        m.source.as_str(),
        EVALUATOR_VERSION
    );
    format!("sha256:{:x}", Sha256::digest(material.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metrics::compute_window;
    use crate::metrics::fixtures::{healthy as fixture_healthy, regression as fixture_regression};

    fn all() -> Vec<String> {
        [
            "payment_failure_rate",
            "error_rate",
            "p95_latency",
            "sample_sufficiency",
        ]
        .map(String::from)
        .to_vec()
    }

    fn ctx<'a>(protected: &'a [String]) -> EvaluationContext<'a> {
        EvaluationContext {
            production: false,
            stale: false,
            require_fresh_evidence: true,
            policy_snapshot_hash: "sha256:policy",
            protected_checks: protected,
        }
    }

    fn metrics(events: &[crate::EventSample]) -> WindowMetrics {
        compute_window(events, Some("payment.failed"))
    }

    #[test]
    fn healthy_window_passes_all_four_checks() {
        let p = all();
        let d = evaluate(
            &metrics(&fixture_healthy()),
            &Thresholds::default(),
            &ctx(&p),
        );
        assert_eq!((d.result, d.reason), (Outcome::Pass, "all_checks_passed"));
        assert!(d.checks.iter().all(|c| c.passed == Some(true)));
    }

    #[test]
    fn regression_window_blocks_with_three_failed_checks() {
        let p = all();
        let d = evaluate(
            &metrics(&fixture_regression()),
            &Thresholds::default(),
            &ctx(&p),
        );
        assert_eq!((d.result, d.reason), (Outcome::Block, "threshold_exceeded"));
        let failed: Vec<&str> = d
            .checks
            .iter()
            .filter(|c| c.passed == Some(false))
            .map(|c| c.name)
            .collect();
        assert_eq!(
            failed,
            ["payment_failure_rate", "error_rate", "p95_latency"]
        );
        assert_eq!(
            d.checks[3].passed,
            Some(true),
            "sample sufficiency still passes"
        );
    }

    #[test]
    fn comparators_are_inclusive_at_the_boundary() {
        let p = all();
        let mut m = metrics(&fixture_healthy());
        m.payment_failure_rate = Some(1.5);
        m.error_rate = Some(2.0);
        m.p95_latency_ms = Some(500);
        let d = evaluate(&m, &Thresholds::default(), &ctx(&p));
        assert_eq!(d.result, Outcome::Pass);
        m.error_rate = Some(2.0001);
        assert_eq!(
            evaluate(&m, &Thresholds::default(), &ctx(&p)).result,
            Outcome::Block
        );
    }

    #[test]
    fn sample_count_exactly_at_minimum_is_sufficient_and_one_below_is_unknown() {
        let p = all();
        let mut m = metrics(&fixture_healthy());
        m.count_total = 100;
        assert_eq!(
            evaluate(&m, &Thresholds::default(), &ctx(&p)).result,
            Outcome::Pass
        );
        m.count_total = 99;
        let d = evaluate(&m, &Thresholds::default(), &ctx(&p));
        assert_eq!(
            (d.result, d.reason),
            (Outcome::Unknown, "insufficient_samples")
        );
    }

    #[test]
    fn unknown_precedes_thresholds_even_when_values_would_block() {
        let p = all();
        let mut m = metrics(&fixture_regression());
        m.count_total = 50;
        assert_eq!(
            evaluate(&m, &Thresholds::default(), &ctx(&p)).result,
            Outcome::Unknown,
            "insufficient evidence can never block or pass"
        );
    }

    #[test]
    fn a_missing_metric_propagates_to_unknown_not_pass() {
        let p = all();
        // no business-metric mapping: payment_failure_rate is null
        let m = compute_window(&fixture_healthy(), None);
        let d = evaluate(&m, &Thresholds::default(), &ctx(&p));
        assert_eq!((d.result, d.reason), (Outcome::Unknown, "metric_missing"));
        assert_eq!(d.checks[0].observed, None);
        assert_eq!(d.checks[0].passed, None);
        // too few latency samples: p95 is unknown even with plenty of events
        let mut m = metrics(&fixture_healthy());
        m.latency_samples = 19;
        assert_eq!(
            evaluate(&m, &Thresholds::default(), &ctx(&p)).reason,
            "metric_missing"
        );
    }

    #[test]
    fn unprotected_checks_are_reported_but_do_not_decide() {
        let only_errors = vec!["error_rate".to_string(), "sample_sufficiency".to_string()];
        let m = compute_window(&fixture_healthy(), None); // pfr null but unprotected here
        let d = evaluate(&m, &Thresholds::default(), &ctx(&only_errors));
        assert_eq!(d.result, Outcome::Pass);
    }

    #[test]
    fn production_refuses_synthetic_and_mixed_evidence() {
        let p = all();
        let mut events = fixture_healthy();
        events.iter_mut().for_each(|e| e.synthetic = true);
        let m = metrics(&events);
        let mut c = ctx(&p);
        c.production = true;
        let d = evaluate(&m, &Thresholds::default(), &c);
        assert_eq!(
            (d.result, d.reason),
            (Outcome::Unknown, "synthetic_in_production")
        );
        events[0].synthetic = false; // mixed
        assert_eq!(
            evaluate(&metrics(&events), &Thresholds::default(), &c).reason,
            "synthetic_in_production"
        );
        // the same evidence is usable outside production so the demo works
        assert_eq!(
            evaluate(&metrics(&events), &Thresholds::default(), &ctx(&p)).result,
            Outcome::Pass
        );
    }

    #[test]
    fn stale_evidence_is_unknown_when_freshness_is_required() {
        let p = all();
        let m = metrics(&fixture_healthy());
        let mut c = ctx(&p);
        c.stale = true;
        assert_eq!(
            evaluate(&m, &Thresholds::default(), &c).reason,
            "stale_evidence"
        );
        c.require_fresh_evidence = false;
        assert_eq!(
            evaluate(&m, &Thresholds::default(), &c).result,
            Outcome::Pass
        );
    }

    #[test]
    fn same_inputs_give_the_same_decision_and_hash_and_any_change_changes_the_hash() {
        let p = all();
        let m = metrics(&fixture_healthy());
        let a = evaluate(&m, &Thresholds::default(), &ctx(&p));
        let b = evaluate(&m, &Thresholds::default(), &ctx(&p));
        assert_eq!(a, b);
        assert!(a.inputs_hash.starts_with("sha256:"));
        let mut m2 = m.clone();
        m2.error_rate = Some(0.9);
        assert_ne!(
            a.inputs_hash,
            evaluate(&m2, &Thresholds::default(), &ctx(&p)).inputs_hash
        );
        let mut c = ctx(&p);
        c.policy_snapshot_hash = "sha256:other";
        assert_ne!(
            a.inputs_hash,
            evaluate(&m, &Thresholds::default(), &c).inputs_hash
        );
    }

    #[test]
    fn checks_serialise_with_null_for_unknown() {
        let p = all();
        let d = evaluate(
            &compute_window(&fixture_healthy(), None),
            &Thresholds::default(),
            &ctx(&p),
        );
        let json = serde_json::to_value(&d.checks).unwrap();
        assert!(json[0]["observed"].is_null());
        assert!(json[0]["passed"].is_null());
        assert_eq!(json[1]["comparator"], "lte");
    }
}
