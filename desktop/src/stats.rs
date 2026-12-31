//! PollScope statistics core — Rust port of the web version's `stats.js`.
//! Pure functions, no UI access, so the test suite runs headless.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub mean_hz: f64,
    pub median_hz: f64,
    pub p95_interval_ms: f64,
    pub jitter_ms: f64,
    pub max_interval_ms: f64,
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = ((p * sorted.len() as f64).floor() as usize).min(sorted.len() - 1);
    sorted[idx]
}

pub fn summarize(intervals_ms: &[f64]) -> Summary {
    let xs: Vec<f64> = intervals_ms
        .iter()
        .copied()
        .filter(|x| x.is_finite() && *x > 0.0)
        .collect();
    if xs.is_empty() {
        return Summary {
            count: 0,
            mean_hz: 0.0,
            median_hz: 0.0,
            p95_interval_ms: 0.0,
            jitter_ms: 0.0,
            max_interval_ms: 0.0,
        };
    }
    let mut sorted = xs.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mean = xs.iter().sum::<f64>() / xs.len() as f64;
    let median = percentile(&sorted, 0.5);
    let variance = xs.iter().map(|b| (b - mean).powi(2)).sum::<f64>() / xs.len() as f64;
    Summary {
        count: xs.len(),
        mean_hz: 1000.0 / mean,
        median_hz: 1000.0 / median,
        p95_interval_ms: percentile(&sorted, 0.95),
        jitter_ms: variance.sqrt(),
        max_interval_ms: *sorted.last().unwrap(),
    }
}

/// Snap a measured rate to the nearest standard polling tier when it is
/// within 12% of it, so users see "1000 Hz" instead of "987 Hz".
pub const TIERS: [u32; 7] = [125, 250, 500, 1000, 2000, 4000, 8000];

pub fn nearest_tier(hz: f64) -> Option<u32> {
    let mut best: Option<u32> = None;
    for t in TIERS {
        let t = t as f64;
        if (hz - t).abs() / t <= 0.12
            && best.is_none_or(|b| (hz - t).abs() < (hz - b as f64).abs())
        {
            best = Some(t as u32);
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perfect_1000hz() {
        let s = summarize(&vec![1.0; 500]);
        assert_eq!(s.count, 500);
        assert!((s.mean_hz - 1000.0).abs() < 0.01);
        assert!(s.jitter_ms.abs() < 0.01);
    }

    #[test]
    fn jittery_500hz() {
        let xs: Vec<f64> = (0..400)
            .map(|i| if i % 2 == 1 { 2.5 } else { 1.5 })
            .collect();
        let s = summarize(&xs);
        assert!((s.mean_hz - 500.0).abs() < 0.01);
        assert!(s.jitter_ms > 0.4);
        assert!(s.p95_interval_ms >= 2.5);
    }

    #[test]
    fn empty_and_garbage() {
        assert_eq!(summarize(&[]).count, 0);
        assert_eq!(summarize(&[f64::NAN, -1.0, 0.0]).count, 0);
    }

    #[test]
    fn tier_snapping() {
        assert_eq!(nearest_tier(987.0), Some(1000));
        assert_eq!(nearest_tier(4012.0), Some(4000));
        assert_eq!(nearest_tier(640.0), None);
    }
}
