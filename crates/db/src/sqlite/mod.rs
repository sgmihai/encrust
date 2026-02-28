use async_trait::async_trait;
use chrono::Utc;
use sqlx::{SqlitePool, sqlite::SqlitePoolOptions};
use uuid::Uuid;

use common::{
    errors::{AppError, Result},
    types::{
        chunk::{Chunk, ChunkStatus, ChunkType, NewChunk},
        client::{ClientInfo, ClientStatus, NewClient},
        job::{Job, JobFilter, JobStatus, NewJob, SourceType},
        user::{NewUser, User},
    },
};

use crate::{
    models::{ts_to_dt, dt_to_ts, parse_uuid, ChunkRow, ClientRow, JobRow, UserRow},
    traits::{DbBackend, EffortSummary, NewEffortRecord},
};

pub struct SqliteDb {
    pool: SqlitePool,
}

impl SqliteDb {
    pub async fn new(database_url: &str) -> Result<Self> {
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect(database_url)
            .await
            .map_err(|e| AppError::Database(format!("Failed to connect: {}", e)))?;

        // Enable WAL mode for better concurrency
        sqlx::query("PRAGMA journal_mode=WAL")
            .execute(&pool)
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;

        sqlx::query("PRAGMA foreign_keys=ON")
            .execute(&pool)
            .await
            .map_err(|e| AppError::Database(e.to_string()))?;

        Ok(Self { pool })
    }

    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }
}

fn map_db_err(e: sqlx::Error) -> AppError {
    AppError::Database(e.to_string())
}

fn job_from_row(row: JobRow) -> Result<Job> {
    Ok(Job {
        id: parse_uuid(&row.id),
        user_id: parse_uuid(&row.user_id),
        priority: row.priority,
        status: row.status.parse().map_err(|e: String| AppError::Database(e))?,
        source_type: row.source_type.parse().map_err(|e: String| AppError::Database(e))?,
        source_path: row.source_path,
        codec: row.codec,
        encoder_name: row.encoder_name,
        encoder_params: serde_json::from_str(&row.encoder_params)
            .unwrap_or(serde_json::json!({})),
        resolution: row.resolution,
        hdr_to_sdr: row.hdr_to_sdr != 0,
        crop_params: row.crop_params.and_then(|s| serde_json::from_str(&s).ok()),
        frame_range_start: row.frame_range_start,
        frame_range_end: row.frame_range_end,
        reassembly_enabled: row.reassembly_enabled != 0,
        output_path: row.output_path,
        total_chunks: row.total_chunks,
        completed_chunks: row.completed_chunks,
        failed_chunks: row.failed_chunks,
        created_at: ts_to_dt(row.created_at),
        updated_at: ts_to_dt(row.updated_at),
        started_at: row.started_at.map(ts_to_dt),
        completed_at: row.completed_at.map(ts_to_dt),
        error_message: row.error_message,
    })
}

fn chunk_from_row(row: ChunkRow) -> Result<Chunk> {
    Ok(Chunk {
        id: parse_uuid(&row.id),
        job_id: parse_uuid(&row.job_id),
        scene_index: row.scene_index,
        chunk_type: row.chunk_type.parse().map_err(|e: String| AppError::Database(e))?,
        start_time_ms: row.start_time_ms,
        duration_ms: row.duration_ms,
        priority: row.priority,
        estimated_cost: row.estimated_cost,
        source_path: row.source_path,
        output_path: row.output_path,
        assigned_client_id: row.assigned_client_id.as_deref().map(parse_uuid),
        status: row.status.parse().map_err(|e: String| AppError::Database(e))?,
        retry_count: row.retry_count,
        max_retries: row.max_retries,
        progress_pct: row.progress_pct,
        eta_seconds: row.eta_seconds,
        encoder_id: row.encoder_id.as_deref().map(parse_uuid),
        created_at: ts_to_dt(row.created_at),
        updated_at: ts_to_dt(row.updated_at),
        assigned_at: row.assigned_at.map(ts_to_dt),
        completed_at: row.completed_at.map(ts_to_dt),
        error_message: row.error_message,
    })
}

fn client_from_row(row: ClientRow) -> Result<ClientInfo> {
    Ok(ClientInfo {
        id: parse_uuid(&row.id),
        user_id: parse_uuid(&row.user_id),
        hostname: row.hostname,
        first_seen: ts_to_dt(row.first_seen),
        last_seen: ts_to_dt(row.last_seen),
        status: row.status.parse().map_err(|e: String| AppError::Database(e))?,
        trust_score: row.trust_score,
        total_chunks: row.total_chunks,
        failed_chunks: row.failed_chunks,
        capabilities: None,
    })
}

fn user_from_row(row: UserRow) -> User {
    User {
        id: parse_uuid(&row.id),
        username: row.username,
        api_key_hash: row.api_key,
        created_at: ts_to_dt(row.created_at),
        updated_at: ts_to_dt(row.updated_at),
        is_active: row.is_active != 0,
    }
}

#[async_trait]
impl DbBackend for SqliteDb {
    // ── Users ──────────────────────────────────────────────────────────────────

    async fn create_user(&self, user: &NewUser) -> Result<User> {
        let id = Uuid::new_v4();
        let now = Utc::now().timestamp();
        // In production, hash the API key before storing
        sqlx::query(
            "INSERT INTO users (id, username, api_key, created_at, updated_at) VALUES (?, ?, ?, ?, ?)"
        )
        .bind(id.to_string())
        .bind(&user.username)
        .bind(&user.api_key)
        .bind(now)
        .bind(now)
        .execute(&self.pool)
        .await
        .map_err(map_db_err)?;

        Ok(User {
            id,
            username: user.username.clone(),
            api_key_hash: user.api_key.clone(),
            created_at: ts_to_dt(now),
            updated_at: ts_to_dt(now),
            is_active: true,
        })
    }

    async fn get_user_by_id(&self, id: &Uuid) -> Result<Option<User>> {
        let row = sqlx::query_as::<_, UserRow>("SELECT * FROM users WHERE id = ?")
            .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await
            .map_err(map_db_err)?;
        Ok(row.map(user_from_row))
    }

    async fn get_user_by_api_key_hash(&self, hash: &str) -> Result<Option<User>> {
        let row = sqlx::query_as::<_, UserRow>("SELECT * FROM users WHERE api_key = ?")
            .bind(hash)
            .fetch_optional(&self.pool)
            .await
            .map_err(map_db_err)?;
        Ok(row.map(user_from_row))
    }

    // ── Jobs ───────────────────────────────────────────────────────────────────

    async fn create_job(&self, job: &NewJob) -> Result<Job> {
        let id = Uuid::new_v4();
        let now = Utc::now().timestamp();
        let encoder_params = serde_json::to_string(&job.encoder_params)
            .unwrap_or_else(|_| "{}".to_string());
        let crop_params = job.crop_params.as_ref()
            .and_then(|v| serde_json::to_string(v).ok());

        sqlx::query(
            r#"INSERT INTO jobs (
                id, user_id, priority, status, source_type, source_path,
                codec, encoder_name, encoder_params, resolution, hdr_to_sdr,
                crop_params, frame_range_start, frame_range_end,
                reassembly_enabled, created_at, updated_at
            ) VALUES (?, ?, ?, 'pending', ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#
        )
        .bind(id.to_string())
        .bind(job.user_id.to_string())
        .bind(job.priority)
        .bind(job.source_type.to_string())
        .bind(&job.source_path)
        .bind(&job.codec)
        .bind(&job.encoder_name)
        .bind(&encoder_params)
        .bind(&job.resolution)
        .bind(job.hdr_to_sdr as i32)
        .bind(&crop_params)
        .bind(job.frame_range_start)
        .bind(job.frame_range_end)
        .bind(job.reassembly_enabled as i32)
        .bind(now)
        .bind(now)
        .execute(&self.pool)
        .await
        .map_err(map_db_err)?;

        self.get_job(&id).await?.ok_or_else(|| AppError::Internal("Job not found after insert".into()))
    }

    async fn get_job(&self, id: &Uuid) -> Result<Option<Job>> {
        let row = sqlx::query_as::<_, JobRow>("SELECT * FROM jobs WHERE id = ?")
            .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await
            .map_err(map_db_err)?;
        row.map(job_from_row).transpose()
    }

    async fn update_job_status(&self, id: &Uuid, status: JobStatus) -> Result<()> {
        let now = Utc::now().timestamp();
        sqlx::query("UPDATE jobs SET status = ?, updated_at = ? WHERE id = ?")
            .bind(status.to_string())
            .bind(now)
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(map_db_err)?;
        Ok(())
    }

    async fn update_job_chunk_counts(&self, id: &Uuid, total: i32, completed: i32, failed: i32) -> Result<()> {
        let now = Utc::now().timestamp();
        sqlx::query(
            "UPDATE jobs SET total_chunks = ?, completed_chunks = ?, failed_chunks = ?, updated_at = ? WHERE id = ?"
        )
        .bind(total)
        .bind(completed)
        .bind(failed)
        .bind(now)
        .bind(id.to_string())
        .execute(&self.pool)
        .await
        .map_err(map_db_err)?;
        Ok(())
    }

    async fn list_jobs(&self, filter: &JobFilter) -> Result<Vec<Job>> {
        // Build dynamic query
        let mut query = "SELECT * FROM jobs WHERE 1=1".to_string();
        if filter.user_id.is_some() {
            query.push_str(" AND user_id = ?");
        }
        if filter.status.is_some() {
            query.push_str(" AND status = ?");
        }
        query.push_str(" ORDER BY priority DESC, created_at ASC");
        if filter.limit.is_some() {
            query.push_str(" LIMIT ?");
        }
        if filter.offset.is_some() {
            query.push_str(" OFFSET ?");
        }

        let mut q = sqlx::query_as::<_, JobRow>(&query);
        if let Some(uid) = &filter.user_id {
            q = q.bind(uid.to_string());
        }
        if let Some(status) = &filter.status {
            q = q.bind(status.to_string());
        }
        if let Some(limit) = filter.limit {
            q = q.bind(limit);
        }
        if let Some(offset) = filter.offset {
            q = q.bind(offset);
        }

        let rows = q.fetch_all(&self.pool).await.map_err(map_db_err)?;
        rows.into_iter().map(job_from_row).collect()
    }

    async fn delete_job(&self, id: &Uuid) -> Result<()> {
        sqlx::query("DELETE FROM jobs WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(map_db_err)?;
        Ok(())
    }

    // ── Chunks ─────────────────────────────────────────────────────────────────

    async fn create_chunks(&self, chunks: &[NewChunk]) -> Result<Vec<Chunk>> {
        let now = Utc::now().timestamp();
        let mut result = Vec::with_capacity(chunks.len());

        for chunk in chunks {
            let id = Uuid::new_v4();
            sqlx::query(
                r#"INSERT INTO chunks (
                    id, job_id, scene_index, chunk_type, start_time_ms, duration_ms,
                    priority, estimated_cost, source_path, status, retry_count,
                    max_retries, progress_pct, created_at, updated_at
                ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 'pending', 0, ?, 0.0, ?, ?)"#
            )
            .bind(id.to_string())
            .bind(chunk.job_id.to_string())
            .bind(chunk.scene_index)
            .bind(chunk.chunk_type.to_string())
            .bind(chunk.start_time_ms)
            .bind(chunk.duration_ms)
            .bind(chunk.priority)
            .bind(chunk.estimated_cost)
            .bind(&chunk.source_path)
            .bind(chunk.max_retries)
            .bind(now)
            .bind(now)
            .execute(&self.pool)
            .await
            .map_err(map_db_err)?;

            if let Some(c) = self.get_chunk(&id).await? {
                result.push(c);
            }
        }

        Ok(result)
    }

    async fn get_chunk(&self, id: &Uuid) -> Result<Option<Chunk>> {
        let row = sqlx::query_as::<_, ChunkRow>("SELECT * FROM chunks WHERE id = ?")
            .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await
            .map_err(map_db_err)?;
        row.map(chunk_from_row).transpose()
    }

    async fn update_chunk_status(&self, id: &Uuid, status: ChunkStatus) -> Result<()> {
        let now = Utc::now().timestamp();
        sqlx::query("UPDATE chunks SET status = ?, updated_at = ? WHERE id = ?")
            .bind(status.to_string())
            .bind(now)
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(map_db_err)?;
        Ok(())
    }

    async fn assign_chunk(&self, chunk_id: &Uuid, client_id: &Uuid) -> Result<()> {
        let now = Utc::now().timestamp();
        sqlx::query(
            "UPDATE chunks SET assigned_client_id = ?, status = 'assigned', assigned_at = ?, updated_at = ? WHERE id = ?"
        )
        .bind(client_id.to_string())
        .bind(now)
        .bind(now)
        .bind(chunk_id.to_string())
        .execute(&self.pool)
        .await
        .map_err(map_db_err)?;
        Ok(())
    }

    async fn get_pending_chunks(&self, limit: usize) -> Result<Vec<Chunk>> {
        let rows = sqlx::query_as::<_, ChunkRow>(
            "SELECT * FROM chunks WHERE status = 'pending' ORDER BY priority DESC, created_at ASC LIMIT ?"
        )
        .bind(limit as i64)
        .fetch_all(&self.pool)
        .await
        .map_err(map_db_err)?;
        rows.into_iter().map(chunk_from_row).collect()
    }

    async fn get_chunks_for_job(&self, job_id: &Uuid) -> Result<Vec<Chunk>> {
        let rows = sqlx::query_as::<_, ChunkRow>(
            "SELECT * FROM chunks WHERE job_id = ? ORDER BY scene_index ASC"
        )
        .bind(job_id.to_string())
        .fetch_all(&self.pool)
        .await
        .map_err(map_db_err)?;
        rows.into_iter().map(chunk_from_row).collect()
    }

    async fn update_chunk_progress(&self, id: &Uuid, progress_pct: f64, eta_seconds: Option<i64>) -> Result<()> {
        let now = Utc::now().timestamp();
        sqlx::query(
            "UPDATE chunks SET progress_pct = ?, eta_seconds = ?, updated_at = ? WHERE id = ?"
        )
        .bind(progress_pct)
        .bind(eta_seconds)
        .bind(now)
        .bind(id.to_string())
        .execute(&self.pool)
        .await
        .map_err(map_db_err)?;
        Ok(())
    }

    async fn complete_chunk(&self, id: &Uuid, output_path: &str) -> Result<()> {
        let now = Utc::now().timestamp();
        sqlx::query(
            "UPDATE chunks SET status = 'complete', output_path = ?, completed_at = ?, progress_pct = 100.0, updated_at = ? WHERE id = ?"
        )
        .bind(output_path)
        .bind(now)
        .bind(now)
        .bind(id.to_string())
        .execute(&self.pool)
        .await
        .map_err(map_db_err)?;
        Ok(())
    }

    async fn fail_chunk(&self, id: &Uuid, error: &str) -> Result<()> {
        let now = Utc::now().timestamp();
        sqlx::query(
            "UPDATE chunks SET status = 'failed', error_message = ?, retry_count = retry_count + 1, updated_at = ? WHERE id = ?"
        )
        .bind(error)
        .bind(now)
        .bind(id.to_string())
        .execute(&self.pool)
        .await
        .map_err(map_db_err)?;
        Ok(())
    }

    // ── Clients ────────────────────────────────────────────────────────────────

    async fn register_client(&self, client: &NewClient) -> Result<ClientInfo> {
        let now = Utc::now().timestamp();
        sqlx::query(
            r#"INSERT INTO clients (id, user_id, api_key, hostname, first_seen, last_seen, status)
               VALUES (?, ?, ?, ?, ?, ?, 'offline')"#
        )
        .bind(client.id.to_string())
        .bind(client.user_id.to_string())
        .bind(&client.api_key_hash)
        .bind(&client.hostname)
        .bind(now)
        .bind(now)
        .execute(&self.pool)
        .await
        .map_err(map_db_err)?;

        self.get_client(&client.id).await?.ok_or_else(|| AppError::Internal("Client not found after insert".into()))
    }

    async fn get_client(&self, id: &Uuid) -> Result<Option<ClientInfo>> {
        let row = sqlx::query_as::<_, ClientRow>("SELECT * FROM clients WHERE id = ?")
            .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await
            .map_err(map_db_err)?;
        row.map(client_from_row).transpose()
    }

    async fn update_client_trust(&self, id: &Uuid, score: f64) -> Result<()> {
        sqlx::query("UPDATE clients SET trust_score = ? WHERE id = ?")
            .bind(score)
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(map_db_err)?;
        Ok(())
    }

    async fn update_client_last_seen(&self, id: &Uuid) -> Result<()> {
        let now = Utc::now().timestamp();
        sqlx::query("UPDATE clients SET last_seen = ?, status = 'online' WHERE id = ?")
            .bind(now)
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(map_db_err)?;
        Ok(())
    }

    async fn list_clients(&self) -> Result<Vec<ClientInfo>> {
        let rows = sqlx::query_as::<_, ClientRow>("SELECT * FROM clients ORDER BY last_seen DESC")
            .fetch_all(&self.pool)
            .await
            .map_err(map_db_err)?;
        rows.into_iter().map(client_from_row).collect()
    }

    // ── Effort ─────────────────────────────────────────────────────────────────

    async fn record_effort(&self, record: &NewEffortRecord) -> Result<()> {
        let id = Uuid::new_v4();
        let now = Utc::now().timestamp();
        sqlx::query(
            r#"INSERT INTO effort_records (
                id, client_id, user_id, job_id, chunk_id,
                wall_time_ms, cpu_time_ms, frames_encoded, data_mb,
                codec, effort_score, recorded_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#
        )
        .bind(id.to_string())
        .bind(record.client_id.to_string())
        .bind(record.user_id.to_string())
        .bind(record.job_id.to_string())
        .bind(record.chunk_id.to_string())
        .bind(record.wall_time_ms)
        .bind(record.cpu_time_ms)
        .bind(record.frames_encoded)
        .bind(record.data_mb)
        .bind(&record.codec)
        .bind(record.effort_score)
        .bind(now)
        .execute(&self.pool)
        .await
        .map_err(map_db_err)?;
        Ok(())
    }

    async fn get_client_effort(&self, client_id: &Uuid) -> Result<EffortSummary> {
        let row: (i64, i64, f64) = sqlx::query_as(
            r#"SELECT
                COALESCE(SUM(wall_time_ms), 0),
                COALESCE(SUM(frames_encoded), 0),
                COALESCE(SUM(effort_score), 0.0)
               FROM effort_records WHERE client_id = ?"#
        )
        .bind(client_id.to_string())
        .fetch_one(&self.pool)
        .await
        .map_err(map_db_err)?;

        Ok(EffortSummary {
            client_id: *client_id,
            total_wall_time_ms: row.0,
            total_frames_encoded: row.1,
            total_effort_score: row.2,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::types::job::NewJob;

    async fn test_db() -> SqliteDb {
        let db = SqliteDb::new("sqlite::memory:").await.unwrap();
        // Run schema manually for in-memory tests
        sqlx::query(include_str!("../../migrations/001_initial_schema.sql"))
            .execute(db.pool())
            .await
            .unwrap();
        db
    }

    #[tokio::test]
    async fn test_create_and_get_user() {
        let db = test_db().await;
        let new_user = NewUser::new("alice", "ak_test_123");
        let user = db.create_user(&new_user).await.unwrap();
        assert_eq!(user.username, "alice");

        let fetched = db.get_user_by_id(&user.id).await.unwrap().unwrap();
        assert_eq!(fetched.id, user.id);
        assert_eq!(fetched.username, "alice");
    }

    #[tokio::test]
    async fn test_create_and_get_job() {
        let db = test_db().await;
        let user = db.create_user(&NewUser::new("bob", "ak_bob")).await.unwrap();

        let new_job = NewJob::new(user.id, "/tmp/video.mp4", "av1", "svt-av1");
        let job = db.create_job(&new_job).await.unwrap();
        assert_eq!(job.codec, "av1");
        assert_eq!(job.status, JobStatus::Pending);

        let fetched = db.get_job(&job.id).await.unwrap().unwrap();
        assert_eq!(fetched.id, job.id);
    }

    #[tokio::test]
    async fn test_create_chunks() {
        let db = test_db().await;
        let user = db.create_user(&NewUser::new("carol", "ak_carol")).await.unwrap();
        let job = db.create_job(&NewJob::new(user.id, "/tmp/v.mp4", "av1", "svt-av1")).await.unwrap();

        let chunks = vec![
            NewChunk::video(job.id, 0, 0, 5000, "/tmp/chunk_0.mkv"),
            NewChunk::video(job.id, 1, 5000, 5000, "/tmp/chunk_1.mkv"),
        ];
        let created = db.create_chunks(&chunks).await.unwrap();
        assert_eq!(created.len(), 2);
        assert_eq!(created[0].scene_index, 0);
        assert_eq!(created[1].scene_index, 1);
    }

    #[tokio::test]
    async fn test_job_status_update() {
        let db = test_db().await;
        let user = db.create_user(&NewUser::new("dave", "ak_dave")).await.unwrap();
        let job = db.create_job(&NewJob::new(user.id, "/tmp/v.mp4", "av1", "svt-av1")).await.unwrap();

        db.update_job_status(&job.id, JobStatus::Encoding).await.unwrap();
        let updated = db.get_job(&job.id).await.unwrap().unwrap();
        assert_eq!(updated.status, JobStatus::Encoding);
    }

    #[tokio::test]
    async fn test_register_client() {
        let db = test_db().await;
        let user = db.create_user(&NewUser::new("eve", "ak_eve")).await.unwrap();

        let client_id = Uuid::new_v4();
        let new_client = NewClient {
            id: client_id,
            user_id: user.id,
            api_key_hash: "hashed_key".to_string(),
            hostname: Some("worker-01".to_string()),
        };
        let client = db.register_client(&new_client).await.unwrap();
        assert_eq!(client.id, client_id);
        assert_eq!(client.trust_score, 1.0);
    }
}
