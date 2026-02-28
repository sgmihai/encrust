use std::collections::VecDeque;
use uuid::Uuid;

/// A single performance data point.
#[derive(Debug, Clone)]
pub struct PerformancePoint {
    pub expected_ms: i64,
    pub actual_ms: i64,
    pub recorded_at: std::time::Instant,
}

/// Maintains a sliding window of performance history per client.
pub struct PerformanceHistory {
    window_size: usize,
    history: std::collections::HashMap<Uuid, VecDeque<PerformancePoint>>,
}

impl PerformanceHistory {
    pub fn new(window_size: usize) -> Self {
        Self {
            window_size,
            history: std::collections::HashMap::new(),
        }
    }

    pub fn record(&mut self, client_id: Uuid, expected_ms: i64, actual_ms: i64) {
        let window = self.history.entry(client_id).or_insert_with(VecDeque::new);
        window.push_back(PerformancePoint {
            expected_ms,
            actual_ms,
            recorded_at: std::time::Instant::now(),
        });
        while window.len() > self.window_size {
            window.pop_front();
        }
    }

    /// Compute the average performance ratio (expected/actual) over the window.
    pub fn average_ratio(&self, client_id: &Uuid) -> Option<f64> {
        let window = self.history.get(client_id)?;
        if window.is_empty() {
            return None;
        }
        let sum: f64 = window
            .iter()
            .map(|p| p.expected_ms as f64 / p.actual_ms.max(1) as f64)
            .sum();
        Some(sum / window.len() as f64)
    }

    pub fn len(&self, client_id: &Uuid) -> usize {
        self.history.get(client_id).map(|w| w.len()).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_history_window() {
        let mut history = PerformanceHistory::new(3);
        let client_id = Uuid::new_v4();

        history.record(client_id, 1000, 1000);
        history.record(client_id, 1000, 1000);
        history.record(client_id, 1000, 1000);
        history.record(client_id, 1000, 1000); // Should evict oldest

        assert_eq!(history.len(&client_id), 3);
    }

    #[test]
    fn test_average_ratio() {
        let mut history = PerformanceHistory::new(10);
        let client_id = Uuid::new_v4();

        // Perfect performance
        history.record(client_id, 1000, 1000);
        let ratio = history.average_ratio(&client_id).unwrap();
        assert!((ratio - 1.0).abs() < 0.001);

        // 2x faster than expected
        history.record(client_id, 1000, 500);
        let ratio = history.average_ratio(&client_id).unwrap();
        assert!((ratio - 1.5).abs() < 0.001); // (1.0 + 2.0) / 2
    }
}
