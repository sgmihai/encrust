use common::types::{chunk::Chunk, client::ClientInfo, job::Job};

/// Pluggable scheduling policy trait.
pub trait SchedulingPolicy: Send + Sync {
    /// Compute a composite score for a chunk (higher = more urgent).
    fn score_chunk(&self, chunk: &Chunk, job: &Job) -> f64;

    /// Select the best client for a given chunk from a list of eligible clients.
    fn select_client<'a>(&self, chunk: &Chunk, clients: &'a [ClientInfo]) -> Option<&'a ClientInfo>;

    /// Determine if a failed chunk should be retried.
    fn should_retry(&self, chunk: &Chunk) -> bool;
}

/// The default scheduling policy as described in the architecture.
pub struct DefaultPolicy {
    pub large_chunk_threshold: f64,
    pub min_trust_threshold: f64,
    pub max_load_threshold: f64,
}

impl Default for DefaultPolicy {
    fn default() -> Self {
        Self {
            large_chunk_threshold: 5.0,
            min_trust_threshold: 0.3,
            max_load_threshold: 0.9,
        }
    }
}

impl SchedulingPolicy for DefaultPolicy {
    fn score_chunk(&self, chunk: &Chunk, job: &Job) -> f64 {
        (job.priority as f64 * 0.7) + (chunk.priority as f64 * 0.3)
    }

    fn select_client<'a>(&self, chunk: &Chunk, clients: &'a [ClientInfo]) -> Option<&'a ClientInfo> {
        // Filter eligible clients
        let mut eligible: Vec<&ClientInfo> = clients
            .iter()
            .filter(|c| c.is_eligible())
            .filter(|c| {
                if let Some(caps) = &c.capabilities {
                    caps.current_load < self.max_load_threshold
                } else {
                    true // No capability info yet, allow
                }
            })
            .collect();

        if eligible.is_empty() {
            return None;
        }

        if chunk.estimated_cost > self.large_chunk_threshold {
            // Prefer clients with higher CPU score for large chunks
            eligible.sort_by(|a, b| {
                let score_a = a.capabilities.as_ref().map(|c| c.cpu_score).unwrap_or(1.0);
                let score_b = b.capabilities.as_ref().map(|c| c.cpu_score).unwrap_or(1.0);
                score_b.partial_cmp(&score_a).unwrap_or(std::cmp::Ordering::Equal)
            });
        } else {
            // Prefer less loaded clients for small chunks
            eligible.sort_by(|a, b| {
                let load_a = a.capabilities.as_ref().map(|c| c.current_load).unwrap_or(0.0);
                let load_b = b.capabilities.as_ref().map(|c| c.current_load).unwrap_or(0.0);
                load_a.partial_cmp(&load_b).unwrap_or(std::cmp::Ordering::Equal)
            });
        }

        // Apply trust score weighting: pick the best trust-weighted client
        eligible.into_iter().max_by(|a, b| {
            a.trust_score.partial_cmp(&b.trust_score).unwrap_or(std::cmp::Ordering::Equal)
        })
    }

    fn should_retry(&self, chunk: &Chunk) -> bool {
        chunk.retry_count < chunk.max_retries
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use common::types::{
        chunk::{Chunk, ChunkStatus, ChunkType},
        client::{ClientCapabilities, ClientInfo, ClientStatus, EncoderRef},
        job::{Job, JobStatus, SourceType},
    };
    use uuid::Uuid;

    fn make_chunk(priority: i32, estimated_cost: f64, retry_count: i32, max_retries: i32) -> Chunk {
        let now = Utc::now();
        Chunk {
            id: Uuid::new_v4(),
            job_id: Uuid::new_v4(),
            scene_index: 0,
            chunk_type: ChunkType::Video,
            start_time_ms: 0,
            duration_ms: 5000,
            priority,
            estimated_cost,
            source_path: "/tmp/chunk.mkv".to_string(),
            output_path: None,
            assigned_client_id: None,
            status: ChunkStatus::Pending,
            retry_count,
            max_retries,
            progress_pct: 0.0,
            eta_seconds: None,
            encoder_id: None,
            created_at: now,
            updated_at: now,
            assigned_at: None,
            completed_at: None,
            error_message: None,
        }
    }

    fn make_job(priority: i32) -> Job {
        let now = Utc::now();
        Job {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            priority,
            status: JobStatus::Encoding,
            source_type: SourceType::Upload,
            source_path: "/tmp/video.mp4".to_string(),
            codec: "av1".to_string(),
            encoder_name: "svt-av1".to_string(),
            encoder_params: serde_json::json!({}),
            resolution: None,
            hdr_to_sdr: false,
            crop_params: None,
            frame_range_start: None,
            frame_range_end: None,
            reassembly_enabled: true,
            output_path: None,
            total_chunks: 10,
            completed_chunks: 0,
            failed_chunks: 0,
            created_at: now,
            updated_at: now,
            started_at: None,
            completed_at: None,
            error_message: None,
        }
    }

    fn make_client(trust_score: f64, current_load: f64) -> ClientInfo {
        let now = Utc::now();
        ClientInfo {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            hostname: None,
            first_seen: now,
            last_seen: now,
            status: ClientStatus::Online,
            trust_score,
            total_chunks: 0,
            failed_chunks: 0,
            capabilities: Some(ClientCapabilities {
                client_id: Uuid::new_v4(),
                cpu_cores: 8,
                cpu_threads: 16,
                ram_total_mb: 32768,
                ram_free_mb: 16384,
                cpu_score: 1.0,
                gpu_available: false,
                gpu_type: None,
                current_load,
                reported_at: now,
                available_encoders: vec![],
            }),
        }
    }

    #[test]
    fn test_score_chunk() {
        let policy = DefaultPolicy::default();
        let chunk = make_chunk(50, 1.0, 0, 3);
        let job = make_job(100);
        let score = policy.score_chunk(&chunk, &job);
        // (100 * 0.7) + (50 * 0.3) = 70 + 15 = 85
        assert!((score - 85.0).abs() < 0.001);
    }

    #[test]
    fn test_select_client_prefers_high_trust() {
        let policy = DefaultPolicy::default();
        let chunk = make_chunk(50, 1.0, 0, 3);
        let clients = vec![
            make_client(0.5, 0.1),
            make_client(0.9, 0.1),
            make_client(0.7, 0.1),
        ];
        let selected = policy.select_client(&chunk, &clients).unwrap();
        assert!((selected.trust_score - 0.9).abs() < 0.001);
    }

    #[test]
    fn test_should_retry() {
        let policy = DefaultPolicy::default();
        let retryable = make_chunk(50, 1.0, 2, 3);
        let exhausted = make_chunk(50, 1.0, 3, 3);
        assert!(policy.should_retry(&retryable));
        assert!(!policy.should_retry(&exhausted));
    }

    #[test]
    fn test_no_eligible_clients() {
        let policy = DefaultPolicy::default();
        let chunk = make_chunk(50, 1.0, 0, 3);
        let clients: Vec<ClientInfo> = vec![];
        assert!(policy.select_client(&chunk, &clients).is_none());
    }
}
