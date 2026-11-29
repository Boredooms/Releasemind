use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Variant {
    Control,
    Treatment,
    None,
}

/// Where a window's evidence came from. `Mixed` means real and synthetic events both appear.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Application,
    Synthetic,
    Mixed,
}

impl Source {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Application => "application",
            Self::Synthetic => "synthetic",
            Self::Mixed => "mixed",
        }
    }
}

#[derive(Debug, Clone)]
pub struct EventSample {
    pub event_type: String,
    pub success: bool,
    pub latency_ms: Option<i32>,
    pub variant: Variant,
    pub identity_hash: Option<String>,
    /// True for `source = synthetic`. `integration` counts as application evidence.
    pub synthetic: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WindowMetrics {
    pub count_total: i64,
    pub count_success: i64,
    pub treatment_count: i64,
    pub control_count: i64,
    /// Percent. `None` when the denominator is zero. Never coerced to 0.
    pub error_rate: Option<f64>,
    pub payment_failure_rate: Option<f64>,
    pub p50_latency_ms: Option<i32>,
    pub p95_latency_ms: Option<i32>,
    pub p99_latency_ms: Option<i32>,
    /// Number of events that carried a latency; the p95 guardrail needs at least 20.
    pub latency_samples: i64,
    pub unique_identities: i64,
    pub source: Source,
}

/// `sorted[ceil(p * len) - 1]`; `None` for an empty list. `sorted` must be ascending.
pub fn nearest_rank(sorted: &[i32], p: f64) -> Option<i32> {
    if sorted.is_empty() {
        return None;
    }
    let rank = (p * sorted.len() as f64).ceil() as usize;
    let idx = rank.clamp(1, sorted.len()) - 1;
    Some(sorted[idx])
}

/// Computes window metrics over the events attributed to the stage window.
///
/// `business_metric` is `projects.settings.business_metric` (for example `payment.failed`). Its domain
/// prefix (`payment.`) selects the business events `P`; failures `Pf` are the business events that
/// failed. Without a mapping, `payment_failure_rate` is `None` (unknown), never a guess.
pub fn compute_window(events: &[EventSample], business_metric: Option<&str>) -> WindowMetrics {
    let n = events.len() as i64;
    let s = events.iter().filter(|e| e.success).count() as i64;
    let treatment = events
        .iter()
        .filter(|e| e.variant == Variant::Treatment)
        .count() as i64;
    let control = events
        .iter()
        .filter(|e| e.variant == Variant::Control)
        .count() as i64;

    let payment_failure_rate = business_metric.and_then(|m| {
        let prefix = format!("{}.", m.split('.').next().unwrap_or(m));
        let p: Vec<&EventSample> = events
            .iter()
            .filter(|e| e.event_type.starts_with(&prefix))
            .collect();
        if p.is_empty() {
            return None;
        }
        let pf = p.iter().filter(|e| e.event_type == m || !e.success).count();
        Some(pf as f64 / p.len() as f64 * 100.0)
    });

    let mut lat: Vec<i32> = events.iter().filter_map(|e| e.latency_ms).collect();
    lat.sort_unstable();

    let ids: HashSet<&str> = events
        .iter()
        .filter_map(|e| e.identity_hash.as_deref())
        .collect();
    let synthetic = events.iter().filter(|e| e.synthetic).count();
    let source = match (synthetic, events.len()) {
        (0, _) => Source::Application,
        (s, n) if s == n => Source::Synthetic,
        _ => Source::Mixed,
    };

    WindowMetrics {
        count_total: n,
        count_success: s,
        treatment_count: treatment,
        control_count: control,
        error_rate: (n > 0).then(|| (n - s) as f64 / n as f64 * 100.0),
        payment_failure_rate,
        p50_latency_ms: nearest_rank(&lat, 0.50),
        p95_latency_ms: nearest_rank(&lat, 0.95),
        p99_latency_ms: nearest_rank(&lat, 0.99),
        latency_samples: lat.len() as i64,
        unique_identities: ids.len() as i64,
        source,
    }
}

#[cfg(test)]
pub(crate) mod fixtures {
    use super::*;

    fn ev(t: &str, ok: bool, lat: Option<i32>) -> EventSample {
        EventSample {
            event_type: t.into(),
            success: ok,
            latency_ms: lat,
            variant: Variant::Treatment,
            identity_hash: None,
            synthetic: false,
        }
    }

    /// 1 000 events: 8 payment failures, 950 latencies <= 280 so the 950th smallest (the p95) is 280.
    pub(crate) fn healthy() -> Vec<EventSample> {
        (0..1000)
            .map(|i| {
                let failed = i < 8;
                let lat = if i < 950 { 280 } else { 300 + i };
                ev(
                    if failed {
                        "payment.failed"
                    } else {
                        "payment.completed"
                    },
                    !failed,
                    Some(lat),
                )
            })
            .collect()
    }

    /// 1 000 events: 24 failures, p95 = 620.
    pub(crate) fn regression() -> Vec<EventSample> {
        (0..1000)
            .map(|i| {
                let failed = i < 24;
                let lat = if i < 950 { 620 } else { 700 + i };
                ev(
                    if failed {
                        "payment.failed"
                    } else {
                        "payment.completed"
                    },
                    !failed,
                    Some(lat),
                )
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::{healthy, regression};
    use super::*;

    fn ev(t: &str, ok: bool, lat: Option<i32>) -> EventSample {
        EventSample {
            event_type: t.into(),
            success: ok,
            latency_ms: lat,
            variant: Variant::Treatment,
            identity_hash: None,
            synthetic: false,
        }
    }

    #[test]
    fn nearest_rank_matches_the_documented_definition() {
        let v: Vec<i32> = (1..=100).collect();
        assert_eq!(
            nearest_rank(&v, 0.95),
            Some(95),
            "for len 100, p95 is the 95th smallest"
        );
        assert_eq!(nearest_rank(&v, 0.50), Some(50));
        assert_eq!(nearest_rank(&v, 0.99), Some(99));
        assert_eq!(nearest_rank(&[], 0.95), None);
        assert_eq!(nearest_rank(&[42], 0.50), Some(42));
        assert_eq!(nearest_rank(&[42], 0.95), Some(42));
        assert_eq!(
            nearest_rank(&[42], 0.99),
            Some(42),
            "a single event gives identical percentiles"
        );
    }

    #[test]
    fn healthy_worked_example() {
        let m = compute_window(&healthy(), Some("payment.failed"));
        assert_eq!((m.count_total, m.count_success), (1000, 992));
        assert!((m.error_rate.unwrap() - 0.8).abs() < 1e-9);
        assert!((m.payment_failure_rate.unwrap() - 0.8).abs() < 1e-9);
        assert_eq!(m.p95_latency_ms, Some(280));
        assert_eq!(m.source, Source::Application);
    }

    #[test]
    fn regression_worked_example() {
        let m = compute_window(&regression(), Some("payment.failed"));
        assert!((m.error_rate.unwrap() - 2.4).abs() < 1e-9);
        assert!((m.payment_failure_rate.unwrap() - 2.4).abs() < 1e-9);
        assert_eq!(m.p95_latency_ms, Some(620));
    }

    #[test]
    fn null_denominators_stay_null_never_zero() {
        let empty = compute_window(&[], Some("payment.failed"));
        assert_eq!(
            (
                empty.error_rate,
                empty.payment_failure_rate,
                empty.p95_latency_ms
            ),
            (None, None, None)
        );
        // no business events in the window
        let only_api = compute_window(&[ev("api.request", true, Some(10))], Some("payment.failed"));
        assert_eq!(only_api.payment_failure_rate, None);
        // no mapping configured
        assert_eq!(compute_window(&healthy(), None).payment_failure_rate, None);
        // no latencies at all
        assert_eq!(
            compute_window(&[ev("api.request", true, None)], None).p95_latency_ms,
            None
        );
    }

    #[test]
    fn source_is_labelled_application_synthetic_or_mixed() {
        let mut e = healthy();
        assert_eq!(compute_window(&e, None).source, Source::Application);
        e[0].synthetic = true;
        assert_eq!(compute_window(&e, None).source, Source::Mixed);
        e.iter_mut().for_each(|x| x.synthetic = true);
        assert_eq!(compute_window(&e, None).source, Source::Synthetic);
    }

    #[test]
    fn variants_and_identities_are_counted_separately() {
        let mut e = vec![
            ev("a.b", true, None),
            ev("a.b", true, None),
            ev("a.b", false, None),
        ];
        e[2].variant = Variant::Control;
        e[0].identity_hash = Some("h1".into());
        e[1].identity_hash = Some("h1".into());
        let m = compute_window(&e, None);
        assert_eq!(
            (m.treatment_count, m.control_count, m.unique_identities),
            (2, 1, 1)
        );
    }

    #[test]
    fn recomputation_is_identical_for_identical_inputs() {
        let e = healthy();
        assert_eq!(
            compute_window(&e, Some("payment.failed")),
            compute_window(&e, Some("payment.failed"))
        );
    }
}
