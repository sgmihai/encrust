use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A specification for a single chunk to be extracted.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkSpec {
    pub scene_index: usize,
    pub start_time_ms: i64,
    pub duration_ms: i64,
    pub estimated_cost: f64,
}

impl ChunkSpec {
    pub fn new(scene_index: usize, start_time_ms: i64, duration_ms: i64) -> Self {
        // Estimate cost proportional to duration (1.0 = 1 second)
        let estimated_cost = duration_ms as f64 / 1000.0;
        Self { scene_index, start_time_ms, duration_ms, estimated_cost }
    }
}

/// A manifest describing all chunks for a job.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkManifest {
    pub job_id: Uuid,
    pub total_duration_ms: i64,
    pub chunks: Vec<ChunkSpec>,
    pub has_audio: bool,
}

impl ChunkManifest {
    pub fn new(job_id: Uuid, total_duration_ms: i64, chunks: Vec<ChunkSpec>, has_audio: bool) -> Self {
        Self { job_id, total_duration_ms, chunks, has_audio }
    }

    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    pub fn total_estimated_cost(&self) -> f64 {
        self.chunks.iter().map(|c| c.estimated_cost).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chunk_manifest() {
        let job_id = Uuid::new_v4();
        let chunks = vec![
            ChunkSpec::new(0, 0, 5000),
            ChunkSpec::new(1, 5000, 5000),
            ChunkSpec::new(2, 10000, 3000),
        ];
        let manifest = ChunkManifest::new(job_id, 13000, chunks, true);

        assert_eq!(manifest.chunk_count(), 3);
        assert!((manifest.total_estimated_cost() - 13.0).abs() < 0.001);
    }

    #[test]
    fn test_chunk_spec_cost_estimation() {
        let spec = ChunkSpec::new(0, 0, 10000); // 10 seconds
        assert!((spec.estimated_cost - 10.0).abs() < 0.001);
    }
}
