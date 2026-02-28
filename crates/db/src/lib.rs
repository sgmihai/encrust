pub mod migrations;
pub mod models;
pub mod sqlite;
pub mod traits;

pub use sqlite::SqliteDb;
pub use traits::DbBackend;

// Allow Arc<T: DbBackend> to be used as DbBackend
use std::sync::Arc;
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
use traits::{EffortSummary, NewEffortRecord};

#[async_trait]
impl<T: DbBackend> DbBackend for Arc<T> {
    async fn create_user(&self, user: &NewUser) -> Result<User> { self.as_ref().create_user(user).await }
    async fn get_user_by_id(&self, id: &Uuid) -> Result<Option<User>> { self.as_ref().get_user_by_id(id).await }
    async fn get_user_by_api_key_hash(&self, hash: &str) -> Result<Option<User>> { self.as_ref().get_user_by_api_key_hash(hash).await }
    async fn create_job(&self, job: &NewJob) -> Result<Job> { self.as_ref().create_job(job).await }
    async fn get_job(&self, id: &Uuid) -> Result<Option<Job>> { self.as_ref().get_job(id).await }
    async fn update_job_status(&self, id: &Uuid, status: JobStatus) -> Result<()> { self.as_ref().update_job_status(id, status).await }
    async fn update_job_chunk_counts(&self, id: &Uuid, total: i32, completed: i32, failed: i32) -> Result<()> { self.as_ref().update_job_chunk_counts(id, total, completed, failed).await }
    async fn list_jobs(&self, filter: &JobFilter) -> Result<Vec<Job>> { self.as_ref().list_jobs(filter).await }
    async fn delete_job(&self, id: &Uuid) -> Result<()> { self.as_ref().delete_job(id).await }
    async fn create_chunks(&self, chunks: &[NewChunk]) -> Result<Vec<Chunk>> { self.as_ref().create_chunks(chunks).await }
    async fn get_chunk(&self, id: &Uuid) -> Result<Option<Chunk>> { self.as_ref().get_chunk(id).await }
    async fn update_chunk_status(&self, id: &Uuid, status: ChunkStatus) -> Result<()> { self.as_ref().update_chunk_status(id, status).await }
    async fn assign_chunk(&self, chunk_id: &Uuid, client_id: &Uuid) -> Result<()> { self.as_ref().assign_chunk(chunk_id, client_id).await }
    async fn get_pending_chunks(&self, limit: usize) -> Result<Vec<Chunk>> { self.as_ref().get_pending_chunks(limit).await }
    async fn get_chunks_for_job(&self, job_id: &Uuid) -> Result<Vec<Chunk>> { self.as_ref().get_chunks_for_job(job_id).await }
    async fn update_chunk_progress(&self, id: &Uuid, progress_pct: f64, eta_seconds: Option<i64>) -> Result<()> { self.as_ref().update_chunk_progress(id, progress_pct, eta_seconds).await }
    async fn complete_chunk(&self, id: &Uuid, output_path: &str) -> Result<()> { self.as_ref().complete_chunk(id, output_path).await }
    async fn fail_chunk(&self, id: &Uuid, error: &str) -> Result<()> { self.as_ref().fail_chunk(id, error).await }
    async fn register_client(&self, client: &NewClient) -> Result<ClientInfo> { self.as_ref().register_client(client).await }
    async fn get_client(&self, id: &Uuid) -> Result<Option<ClientInfo>> { self.as_ref().get_client(id).await }
    async fn update_client_trust(&self, id: &Uuid, score: f64) -> Result<()> { self.as_ref().update_client_trust(id, score).await }
    async fn update_client_last_seen(&self, id: &Uuid) -> Result<()> { self.as_ref().update_client_last_seen(id).await }
    async fn list_clients(&self) -> Result<Vec<ClientInfo>> { self.as_ref().list_clients().await }
    async fn record_effort(&self, record: &NewEffortRecord) -> Result<()> { self.as_ref().record_effort(record).await }
    async fn get_client_effort(&self, client_id: &Uuid) -> Result<EffortSummary> { self.as_ref().get_client_effort(client_id).await }
}
