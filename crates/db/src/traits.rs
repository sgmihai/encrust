use async_trait::async_trait;
use common::{
    errors::Result,
    types::{
        chunk::{Chunk, ChunkStatus, NewChunk},
        client::{ClientInfo, NewClient},
        job::{Job, JobFilter, JobStatus, NewJob},
        user::{NewUser, User},
    },
};
use uuid::Uuid;

/// Effort summary for a client.
#[derive(Debug, Clone)]
pub struct EffortSummary {
    pub client_id: Uuid,
    pub total_wall_time_ms: i64,
    pub total_frames_encoded: i64,
    pub total_effort_score: f64,
}

/// A new effort record to be persisted.
#[derive(Debug, Clone)]
pub struct NewEffortRecord {
    pub client_id: Uuid,
    pub user_id: Uuid,
    pub job_id: Uuid,
    pub chunk_id: Uuid,
    pub wall_time_ms: i64,
    pub cpu_time_ms: Option<i64>,
    pub frames_encoded: i64,
    pub data_mb: f64,
    pub codec: String,
    pub effort_score: f64,
}

/// The main database abstraction trait.
/// All implementations must be Send + Sync + 'static.
#[async_trait]
pub trait DbBackend: Send + Sync + 'static {
    // ── Users ──────────────────────────────────────────────────────────────────

    async fn create_user(&self, user: &NewUser) -> Result<User>;
    async fn get_user_by_id(&self, id: &Uuid) -> Result<Option<User>>;
    async fn get_user_by_api_key_hash(&self, hash: &str) -> Result<Option<User>>;

    // ── Jobs ───────────────────────────────────────────────────────────────────

    async fn create_job(&self, job: &NewJob) -> Result<Job>;
    async fn get_job(&self, id: &Uuid) -> Result<Option<Job>>;
    async fn update_job_status(&self, id: &Uuid, status: JobStatus) -> Result<()>;
    async fn update_job_chunk_counts(
        &self,
        id: &Uuid,
        total: i32,
        completed: i32,
        failed: i32,
    ) -> Result<()>;
    async fn list_jobs(&self, filter: &JobFilter) -> Result<Vec<Job>>;
    async fn delete_job(&self, id: &Uuid) -> Result<()>;

    // ── Chunks ─────────────────────────────────────────────────────────────────

    async fn create_chunks(&self, chunks: &[NewChunk]) -> Result<Vec<Chunk>>;
    async fn get_chunk(&self, id: &Uuid) -> Result<Option<Chunk>>;
    async fn update_chunk_status(&self, id: &Uuid, status: ChunkStatus) -> Result<()>;
    async fn assign_chunk(&self, chunk_id: &Uuid, client_id: &Uuid) -> Result<()>;
    async fn get_pending_chunks(&self, limit: usize) -> Result<Vec<Chunk>>;
    async fn get_chunks_for_job(&self, job_id: &Uuid) -> Result<Vec<Chunk>>;
    async fn update_chunk_progress(&self, id: &Uuid, progress_pct: f64, eta_seconds: Option<i64>) -> Result<()>;
    async fn complete_chunk(&self, id: &Uuid, output_path: &str) -> Result<()>;
    async fn fail_chunk(&self, id: &Uuid, error: &str) -> Result<()>;

    // ── Clients ────────────────────────────────────────────────────────────────

    async fn register_client(&self, client: &NewClient) -> Result<ClientInfo>;
    async fn get_client(&self, id: &Uuid) -> Result<Option<ClientInfo>>;
    async fn update_client_trust(&self, id: &Uuid, score: f64) -> Result<()>;
    async fn update_client_last_seen(&self, id: &Uuid) -> Result<()>;
    async fn list_clients(&self) -> Result<Vec<ClientInfo>>;

    // ── Effort ─────────────────────────────────────────────────────────────────

    async fn record_effort(&self, record: &NewEffortRecord) -> Result<()>;
    async fn get_client_effort(&self, client_id: &Uuid) -> Result<EffortSummary>;
}
