use serde::{Deserialize, Serialize};

/// Reasons for trust score adjustments.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrustAdjustmentReason {
    ChunkCompletedOnTime,
    ChunkCompletedLate,
    ChunkCompletedVeryLate,
    ChunkTimeout,
    ChunkFailed,
    OutputCorrupt,
    ConsecutiveSuccessBonus,
    ManualRestore,
    InactivityDecay,
}

impl std::fmt::Display for TrustAdjustmentReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::ChunkCompletedOnTime => "chunk_completed_on_time",
            Self::ChunkCompletedLate => "chunk_completed_late",
            Self::ChunkCompletedVeryLate => "chunk_completed_very_late",
            Self::ChunkTimeout => "chunk_timeout",
            Self::ChunkFailed => "chunk_failed",
            Self::OutputCorrupt => "output_corrupt",
            Self::ConsecutiveSuccessBonus => "consecutive_success_bonus",
            Self::ManualRestore => "manual_restore",
            Self::InactivityDecay => "inactivity_decay",
        };
        write!(f, "{}", s)
    }
}

/// A trust score adjustment event.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrustAdjustment {
    pub reason: TrustAdjustmentReason,
    pub delta: f64,
    pub new_score: f64,
}

/// Computes trust score adjustments based on events.
pub struct TrustScorer {
    pub min_score: f64,
    pub max_score: f64,
    pub decay_floor: f64,
    pub decay_rate_per_hour: f64,
    pub consecutive_success_threshold: u32,
}

impl Default for TrustScorer {
    fn default() -> Self {
        Self {
            min_score: 0.0,
            max_score: 1.0,
            decay_floor: 0.8,
            decay_rate_per_hour: 0.001,
            consecutive_success_threshold: 10,
        }
    }
}

impl TrustScorer {
    /// Apply a trust adjustment and return the new score.
    pub fn apply(&self, current_score: f64, reason: TrustAdjustmentReason) -> TrustAdjustment {
        let delta = self.delta_for(reason);
        let new_score = (current_score + delta).clamp(self.min_score, self.max_score);
        TrustAdjustment { reason, delta, new_score }
    }

    /// Compute the delta for a given reason.
    pub fn delta_for(&self, reason: TrustAdjustmentReason) -> f64 {
        match reason {
            TrustAdjustmentReason::ChunkCompletedOnTime => 0.01,
            TrustAdjustmentReason::ChunkCompletedLate => 0.0,
            TrustAdjustmentReason::ChunkCompletedVeryLate => -0.02,
            TrustAdjustmentReason::ChunkTimeout => -0.05,
            TrustAdjustmentReason::ChunkFailed => -0.03,
            TrustAdjustmentReason::OutputCorrupt => -0.15,
            TrustAdjustmentReason::ConsecutiveSuccessBonus => 0.05,
            TrustAdjustmentReason::ManualRestore => 0.2,
            TrustAdjustmentReason::InactivityDecay => -self.decay_rate_per_hour,
        }
    }

    /// Apply inactivity decay toward the floor.
    pub fn apply_decay(&self, current_score: f64, hours_inactive: f64) -> f64 {
        if current_score <= self.decay_floor {
            return current_score;
        }
        let decay = self.decay_rate_per_hour * hours_inactive;
        (current_score - decay).max(self.decay_floor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trust_adjustments() {
        let scorer = TrustScorer::default();

        let adj = scorer.apply(1.0, TrustAdjustmentReason::ChunkCompletedOnTime);
        assert!((adj.new_score - 1.0).abs() < 0.001); // Capped at 1.0

        let adj = scorer.apply(1.0, TrustAdjustmentReason::OutputCorrupt);
        assert!((adj.new_score - 0.85).abs() < 0.001);

        let adj = scorer.apply(0.1, TrustAdjustmentReason::ChunkTimeout);
        assert!((adj.new_score - 0.05).abs() < 0.001);

        // Floor at 0.0
        let adj = scorer.apply(0.02, TrustAdjustmentReason::OutputCorrupt);
        assert!((adj.new_score - 0.0).abs() < 0.001);
    }

    #[test]
    fn test_inactivity_decay() {
        let scorer = TrustScorer::default();

        // Score above floor decays
        let new_score = scorer.apply_decay(1.0, 100.0);
        assert!((new_score - 0.9).abs() < 0.001);

        // Score at floor stays at floor
        let new_score = scorer.apply_decay(0.8, 100.0);
        assert!((new_score - 0.8).abs() < 0.001);

        // Score below floor stays unchanged
        let new_score = scorer.apply_decay(0.5, 100.0);
        assert!((new_score - 0.5).abs() < 0.001);
    }

    #[test]
    fn test_trust_score_clamping() {
        let scorer = TrustScorer::default();

        // Cannot exceed 1.0
        let adj = scorer.apply(0.99, TrustAdjustmentReason::ChunkCompletedOnTime);
        assert!(adj.new_score <= 1.0);

        // Cannot go below 0.0
        let adj = scorer.apply(0.01, TrustAdjustmentReason::OutputCorrupt);
        assert!(adj.new_score >= 0.0);
    }
}
