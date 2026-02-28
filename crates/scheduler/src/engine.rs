use std::collections::HashMap;
use std::sync::Mutex;

use common::types::{chunk::Chunk, client::ClientInfo, job::Job};
use uuid::Uuid;

use crate::{
    assignment::Assignment,
    policy::{DefaultPolicy, SchedulingPolicy},
    priority_queue::{ChunkPriorityQueue, QueueEntry},
};

/// The central scheduling engine.
/// Holds the priority queue and dispatches assignments.
pub struct SchedulerEngine {
    queue: Mutex<ChunkPriorityQueue>,
    policy: Box<dyn SchedulingPolicy>,
    /// Cache of chunk metadata needed for assignment decisions
    chunk_cache: Mutex<HashMap<Uuid, Chunk>>,
    /// Cache of job metadata
    job_cache: Mutex<HashMap<Uuid, Job>>,
}

impl SchedulerEngine {
    pub fn new() -> Self {
        Self {
            queue: Mutex::new(ChunkPriorityQueue::new()),
            policy: Box::new(DefaultPolicy::default()),
            chunk_cache: Mutex::new(HashMap::new()),
            job_cache: Mutex::new(HashMap::new()),
        }
    }

    pub fn with_policy(policy: Box<dyn SchedulingPolicy>) -> Self {
        Self {
            queue: Mutex::new(ChunkPriorityQueue::new()),
            policy,
            chunk_cache: Mutex::new(HashMap::new()),
            job_cache: Mutex::new(HashMap::new()),
        }
    }

    /// Enqueue a chunk for scheduling.
    pub fn enqueue(&self, chunk: &Chunk, job: &Job) {
        let score = self.policy.score_chunk(chunk, job);
        let entry = QueueEntry::new(
            chunk.id,
            chunk.job_id,
            job.priority,
            chunk.priority,
            &job.encoder_name,
            chunk.estimated_cost,
        );

        {
            let mut cache = self.chunk_cache.lock().unwrap();
            cache.insert(chunk.id, chunk.clone());
        }
        {
            let mut cache = self.job_cache.lock().unwrap();
            cache.insert(job.id, job.clone());
        }
        {
            let mut q = self.queue.lock().unwrap();
            q.push(entry);
        }

        tracing::debug!(
            chunk_id = %chunk.id,
            job_id = %job.id,
            score = score,
            "Enqueued chunk"
        );
    }

    /// Try to assign the next highest-priority chunk to an available client.
    /// Returns Some(Assignment) if successful, None if no work or no eligible clients.
    pub fn try_assign(&self, available_clients: &[ClientInfo]) -> Option<Assignment> {
        let mut q = self.queue.lock().unwrap();

        // Peek at the top entry
        let entry = q.peek()?.clone();

        // Look up chunk and job from cache
        let chunk_cache = self.chunk_cache.lock().unwrap();
        let job_cache = self.job_cache.lock().unwrap();

        let chunk = chunk_cache.get(&entry.chunk_id)?;
        let job = job_cache.get(&entry.job_id)?;

        // Select best client
        let client = self.policy.select_client(chunk, available_clients)?;

        // Pop the entry now that we have a client
        q.pop();

        let assignment = Assignment::new(entry.chunk_id, entry.job_id, client.id);

        tracing::info!(
            chunk_id = %assignment.chunk_id,
            job_id = %assignment.job_id,
            client_id = %assignment.client_id,
            "Assigned chunk to client"
        );

        Some(assignment)
    }

    /// Re-enqueue a failed chunk for retry.
    pub fn requeue(&self, chunk: &Chunk, job: &Job) {
        tracing::info!(
            chunk_id = %chunk.id,
            retry_count = chunk.retry_count,
            "Re-queuing chunk for retry"
        );
        self.enqueue(chunk, job);
    }

    /// Remove all chunks for a job (e.g., on abort).
    pub fn abort_job(&self, job_id: &Uuid) {
        let mut q = self.queue.lock().unwrap();
        q.remove_job(job_id);
        tracing::info!(job_id = %job_id, "Aborted job from scheduler queue");
    }

    /// Returns the current queue depth.
    pub fn queue_depth(&self) -> usize {
        self.queue.lock().unwrap().len()
    }
}

impl Default for SchedulerEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use common::types::{
        chunk::{Chunk, ChunkStatus, ChunkType},
        client::{ClientInfo, ClientStatus},
        job::{Job, JobStatus, SourceType},
    };

    fn make_chunk(job_id: Uuid, priority: i32) -> Chunk {
        let now = Utc::now();
        Chunk {
            id: Uuid::new_v4(),
            job_id,
            scene_index: 0,
            chunk_type: ChunkType::Video,
            start_time_ms: 0,
            duration_ms: 5000,
            priority,
            estimated_cost: 1.0,
            source_path: "/tmp/chunk.mkv".to_string(),
            output_path: None,
            assigned_client_id: None,
            status: ChunkStatus::Pending,
            retry_count: 0,
            max_retries: 3,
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
            total_chunks: 1,
            completed_chunks: 0,
            failed_chunks: 0,
            created_at: now,
            updated_at: now,
            started_at: None,
            completed_at: None,
            error_message: None,
        }
    }

    fn make_client() -> ClientInfo {
        let now = Utc::now();
        ClientInfo {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            hostname: None,
            first_seen: now,
            last_seen: now,
            status: ClientStatus::Online,
            trust_score: 1.0,
            total_chunks: 0,
            failed_chunks: 0,
            capabilities: None,
        }
    }

    #[test]
    fn test_enqueue_and_assign() {
        let engine = SchedulerEngine::new();
        let job = make_job(50);
        let chunk = make_chunk(job.id, 50);
        let client = make_client();

        engine.enqueue(&chunk, &job);
        assert_eq!(engine.queue_depth(), 1);

        let assignment = engine.try_assign(&[client.clone()]).unwrap();
        assert_eq!(assignment.chunk_id, chunk.id);
        assert_eq!(assignment.client_id, client.id);
        assert_eq!(engine.queue_depth(), 0);
    }

    #[test]
    fn test_no_clients_returns_none() {
        let engine = SchedulerEngine::new();
        let job = make_job(50);
        let chunk = make_chunk(job.id, 50);

        engine.enqueue(&chunk, &job);
        let result = engine.try_assign(&[]);
        assert!(result.is_none());
        // Chunk should still be in queue
        assert_eq!(engine.queue_depth(), 1);
    }

    #[test]
    fn test_abort_job() {
        let engine = SchedulerEngine::new();
        let job = make_job(50);
        let chunk1 = make_chunk(job.id, 50);
        let chunk2 = make_chunk(job.id, 50);

        engine.enqueue(&chunk1, &job);
        engine.enqueue(&chunk2, &job);
        assert_eq!(engine.queue_depth(), 2);

        engine.abort_job(&job.id);
        assert_eq!(engine.queue_depth(), 0);
    }
}
