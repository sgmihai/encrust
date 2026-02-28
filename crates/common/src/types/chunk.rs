use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChunkStatus {
    Pending,
    Assigned,
    Encoding,
    Complete,
    Failed,
    Degraded,
}

impl std::fmt::Display for ChunkStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Pending => "pending",
            Self::Assigned => "assigned",
            Self::Encoding => "encoding",
            Self::Complete => "complete",
            Self::Failed => "failed",
            Self::Degraded => "degraded",
        };
        write!(f, "{}", s)
    }
}

impl std::str::FromStr for ChunkStatus {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "pending" => Ok(Self::Pending),
            "assigned" => Ok(Self::Assigned),
            "encoding" => Ok(Self::Encoding),
            "complete" => Ok(Self::Complete),
            "failed" => Ok(Self::Failed),
            "degraded" => Ok(Self::Degraded),
            other => Err(format!("Unknown chunk status: {}", other)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChunkType {
    Video,
    Audio,
}

impl std::fmt::Display for ChunkType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Video => write!(f, "video"),
            Self::Audio => write!(f, "audio"),
        }
    }
}

impl std::str::FromStr for ChunkType {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "video" => Ok(Self::Video),
            "audio" => Ok(Self::Audio),
            other => Err(format!("Unknown chunk type: {}", other)),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chunk {
    pub id: Uuid,
    pub job_id: Uuid,
    pub scene_index: i32,
    pub chunk_type: ChunkType,
    pub start_time_ms: i64,
    pub duration_ms: i64,
    pub priority: i32,
    pub estimated_cost: f64,
    pub source_path: String,
    pub output_path: Option<String>,
    pub assigned_client_id: Option<Uuid>,
    pub status: ChunkStatus,
    pub retry_count: i32,
    pub max_retries: i32,
    pub progress_pct: f64,
    pub eta_seconds: Option<i64>,
    pub encoder_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub assigned_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewChunk {
    pub job_id: Uuid,
    pub scene_index: i32,
    pub chunk_type: ChunkType,
    pub start_time_ms: i64,
    pub duration_ms: i64,
    pub priority: i32,
    pub estimated_cost: f64,
    pub source_path: String,
    pub max_retries: i32,
}

impl NewChunk {
    pub fn video(job_id: Uuid, scene_index: i32, start_time_ms: i64, duration_ms: i64, source_path: impl Into<String>) -> Self {
        Self {
            job_id,
            scene_index,
            chunk_type: ChunkType::Video,
            start_time_ms,
            duration_ms,
            priority: 50,
            estimated_cost: 1.0,
            source_path: source_path.into(),
            max_retries: 3,
        }
    }
}

/// Represents an assignment of a chunk to a client.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkAssignment {
    pub chunk_id: Uuid,
    pub job_id: Uuid,
    pub client_id: Uuid,
    pub scene_index: i32,
    pub chunk_type: ChunkType,
    pub source_url: String,
    pub start_time_ms: i64,
    pub duration_ms: i64,
    pub encoder_name: String,
    pub encoder_params: serde_json::Value,
    pub output_format: String,
    pub expected_duration_ms: Option<i64>,
    pub priority: i32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chunk_status_roundtrip() {
        for status in [
            ChunkStatus::Pending,
            ChunkStatus::Assigned,
            ChunkStatus::Encoding,
            ChunkStatus::Complete,
            ChunkStatus::Failed,
            ChunkStatus::Degraded,
        ] {
            let s = status.to_string();
            let parsed: ChunkStatus = s.parse().unwrap();
            assert_eq!(status, parsed);
        }
    }

    #[test]
    fn test_chunk_type_roundtrip() {
        assert_eq!("video".parse::<ChunkType>().unwrap(), ChunkType::Video);
        assert_eq!("audio".parse::<ChunkType>().unwrap(), ChunkType::Audio);
        assert!("invalid".parse::<ChunkType>().is_err());
    }

    #[test]
    fn test_new_chunk_video() {
        let job_id = Uuid::new_v4();
        let chunk = NewChunk::video(job_id, 0, 0, 5000, "/tmp/chunk_0.mkv");
        assert_eq!(chunk.chunk_type, ChunkType::Video);
        assert_eq!(chunk.scene_index, 0);
        assert_eq!(chunk.duration_ms, 5000);
        assert_eq!(chunk.max_retries, 3);
    }
}
