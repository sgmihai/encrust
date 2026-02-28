use std::collections::HashMap;
use uuid::Uuid;

/// Tracks encoding performance per client using an exponential moving average.
pub struct PerformanceTracker {
    /// EMA alpha factor
    alpha: f64,
    /// Per-client performance scores
    scores: HashMap<Uuid, f64>,
}

impl Default for PerformanceTracker {
    fn default() -> Self {
        Self {
            alpha: 0.2,
            scores: HashMap::new(),
        }
    }
}

impl PerformanceTracker {
    pub fn new(alpha: f64) -> Self {
        Self { alpha, scores: HashMap::new() }
    }

    /// Record a completed chunk's performance.
    /// `expected_ms` is the server's estimate; `actual_ms` is the real wall time.
    pub fn record(&mut self, client_id: Uuid, expected_ms: i64, actual_ms: i64, cpu_score_factor: f64) {
        if actual_ms <= 0 {
            return;
        }
        let raw_score = (expected_ms as f64 / actual_ms as f64) * cpu_score_factor;
        let current = self.scores.entry(client_id).or_insert(1.0);
        // EMA update
        *current = self.alpha * raw_score + (1.0 - self.alpha) * (*current);
    }

    /// Get the performance score for a client (default 1.0 if unknown).
    pub fn score(&self, client_id: &Uuid) -> f64 {
        *self.scores.get(client_id).unwrap_or(&1.0)
    }

    /// Remove a client's performance history.
    pub fn remove(&mut self, client_id: &Uuid) {
        self.scores.remove(client_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_performance_tracking() {
        let mut tracker = PerformanceTracker::default();
        let client_id = Uuid::new_v4();

        // Unknown client defaults to 1.0
        assert!((tracker.score(&client_id) - 1.0).abs() < 0.001);

        // Record a fast completion (actual < expected → score > 1)
        tracker.record(client_id, 10000, 5000, 1.0);
        let score = tracker.score(&client_id);
        assert!(score > 1.0);

        // Record a slow completion (actual > expected → score < 1)
        tracker.record(client_id, 5000, 10000, 1.0);
        // Score should decrease but still be EMA-smoothed
        let new_score = tracker.score(&client_id);
        assert!(new_score < score);
    }

    #[test]
    fn test_ema_smoothing() {
        let mut tracker = PerformanceTracker::new(0.5);
        let client_id = Uuid::new_v4();

        // Start at 1.0 (default)
        // Record perfect performance (expected == actual)
        tracker.record(client_id, 1000, 1000, 1.0);
        // EMA: 0.5 * 1.0 + 0.5 * 1.0 = 1.0
        assert!((tracker.score(&client_id) - 1.0).abs() < 0.001);
    }
}
