/// Raw DB row structs — separate from domain types.
/// These map directly to SQLite column types.

use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, sqlx::FromRow)]
pub struct JobRow {
    pub id: String,
    pub user_id: String,
    pub priority: i32,
    pub status: String,
    pub source_type: String,
    pub source_path: String,
    pub codec: String,
    pub encoder_name: String,
    pub encoder_params: String, // JSON
    pub resolution: Option<String>,
    pub hdr_to_sdr: i32,
    pub crop_params: Option<String>, // JSON
    pub frame_range_start: Option<i64>,
    pub frame_range_end: Option<i64>,
    pub reassembly_enabled: i32,
    pub output_path: Option<String>,
    pub total_chunks: i32,
    pub completed_chunks: i32,
    pub failed_chunks: i32,
    pub created_at: i64,
    pub updated_at: i64,
    pub started_at: Option<i64>,
    pub completed_at: Option<i64>,
    pub error_message: Option<String>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct ChunkRow {
    pub id: String,
    pub job_id: String,
    pub scene_index: i32,
    pub chunk_type: String,
    pub start_time_ms: i64,
    pub duration_ms: i64,
    pub priority: i32,
    pub estimated_cost: f64,
    pub source_path: String,
    pub output_path: Option<String>,
    pub assigned_client_id: Option<String>,
    pub status: String,
    pub retry_count: i32,
    pub max_retries: i32,
    pub progress_pct: f64,
    pub eta_seconds: Option<i64>,
    pub encoder_id: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
    pub assigned_at: Option<i64>,
    pub completed_at: Option<i64>,
    pub error_message: Option<String>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct ClientRow {
    pub id: String,
    pub user_id: String,
    pub api_key: String,
    pub hostname: Option<String>,
    pub first_seen: i64,
    pub last_seen: i64,
    pub status: String,
    pub trust_score: f64,
    pub total_chunks: i64,
    pub failed_chunks: i64,
}

#[derive(Debug, sqlx::FromRow)]
pub struct UserRow {
    pub id: String,
    pub username: String,
    pub api_key: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub is_active: i32,
}

/// Convert Unix timestamp (seconds) to DateTime<Utc>
pub fn ts_to_dt(ts: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(ts, 0).unwrap_or_else(Utc::now)
}

/// Convert DateTime<Utc> to Unix timestamp (seconds)
pub fn dt_to_ts(dt: &DateTime<Utc>) -> i64 {
    dt.timestamp()
}

/// Parse a UUID string, returning a default on failure
pub fn parse_uuid(s: &str) -> Uuid {
    s.parse().unwrap_or_else(|_| Uuid::nil())
}
