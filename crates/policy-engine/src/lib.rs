//! Pure metric math and guardrail evaluation.
//!
//! * Formulas: docs/09-observability/metric-calculation.md (nearest-rank percentiles, nulls never become zero).
//! * Evaluation: docs/08-release-management/guardrail-engine.md (`UNKNOWN` precedes thresholds; all checks evaluated).
//!
//! No I/O, no clock, no randomness: the same inputs always give the same decision and the same hash.

mod evaluate;
mod metrics;

pub use evaluate::{
    evaluate, Check, Decision, EvaluationContext, Outcome, Thresholds, EVALUATOR_VERSION,
};
pub use metrics::{compute_window, nearest_rank, EventSample, Source, Variant, WindowMetrics};
