use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Pending,
    Splitting,
    Queued,
    Encoding,
    Reassembling,
    Complete,
    Degraded,
    Failed,
    Aborted,
}

impl std::fmt::Display for JobStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = serde_json::to_value(self)
            .ok()
            .and_then(|v| v.as_str().map(|s| s.to_string()))
            .unwrap_or_else(|| format!("{:?}", self));
        write!(f, "{}", s)
    }
}

impl std::str::FromStr for JobStatus {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "pending" => Ok(Self::Pending),
            "splitting" => Ok(Self::Splitting),
            "queued" => Ok(Self::Queued),
            "encoding" => Ok(Self::Encoding),
            "reassembling" => Ok(Self::Reassembling),
            "complete" => Ok(Self::Complete),
            "degraded" => Ok(Self::Degraded),
            "failed" => Ok(Self::Failed),
            "aborted" => Ok(Self::Aborted),
            other => Err(format!("Unknown job status: {}", other)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct JobPriority(pub i32);

impl JobPriority {
    pub const LOW: Self = Self(25);
    pub const NORMAL: Self = Self(50);
    pub const HIGH: Self = Self(75);
    pub const CRITICAL: Self = Self(100);
}

impl Default for JobPriority {
    fn default() -> Self {
        Self::NORMAL
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceType {
    Upload,
    Url,
}

impl std::fmt::Display for SourceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Upload => write!(f, "upload"),
            Self::Url => write!(f, "url"),
        }
    }
}

impl std::str::FromStr for SourceType {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "upload" => Ok(Self::Upload),
            "url" => Ok(Self::Url),
            other => Err(format!("Unknown source type: {}", other)),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Job {
    pub id: Uuid,
    pub user_id: Uuid,
    pub priority: i32,
    pub status: JobStatus,
    pub source_type: SourceType,
    pub source_path: String,
    pub codec: String,
    pub encoder_name: String,
    pub encoder_params: serde_json::Value,
    pub resolution: Option<String>,
    pub hdr_to_sdr: bool,
    pub crop_params: Option<serde_json::Value>,
    pub frame_range_start: Option<i64>,
    pub frame_range_end: Option<i64>,
    pub reassembly_enabled: bool,
    pub output_path: Option<String>,
    pub total_chunks: i32,
    pub completed_chunks: i32,
    pub failed_chunks: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewJob {
    pub user_id: Uuid,
    pub priority: i32,
    pub source_type: SourceType,
    pub source_path: String,
    pub codec: String,
    pub encoder_name: String,
    pub encoder_params: serde_json::Value,
    pub resolution: Option<String>,
    pub hdr_to_sdr: bool,
    pub crop_params: Option<serde_json::Value>,
    pub frame_range_start: Option<i64>,
    pub frame_range_end: Option<i64>,
    pub reassembly_enabled: bool,
}

impl NewJob {
    pub fn new(user_id: Uuid, source_path: impl Into<String>, codec: impl Into<String>, encoder_name: impl Into<String>) -> Self {
        Self {
            user_id,
            priority: 50,
            source_type: SourceType::Upload,
            source_path: source_path.into(),
            codec: codec.into(),
            encoder_name: encoder_name.into(),
            encoder_params: serde_json::json!({}),
            resolution: None,
            hdr_to_sdr: false,
            crop_params: None,
            frame_range_start: None,
            frame_range_end: None,
            reassembly_enabled: true,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct JobFilter {
    pub user_id: Option<Uuid>,
    pub status: Option<JobStatus>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_job_status_display() {
        assert_eq!(JobStatus::Pending.to_string(), "pending");
        assert_eq!(JobStatus::Complete.to_string(), "complete");
        assert_eq!(JobStatus::Encoding.to_string(), "encoding");
    }

    #[test]
    fn test_job_status_from_str() {
        assert_eq!("pending".parse::<JobStatus>().unwrap(), JobStatus::Pending);
        assert_eq!("complete".parse::<JobStatus>().unwrap(), JobStatus::Complete);
        assert!("invalid".parse::<JobStatus>().is_err());
    }

    #[test]
    fn test_job_priority_ordering() {
        assert!(JobPriority::CRITICAL > JobPriority::HIGH);
        assert!(JobPriority::HIGH > JobPriority::NORMAL);
        assert!(JobPriority::NORMAL > JobPriority::LOW);
    }

    #[test]
    fn test_new_job_defaults() {
        let user_id = Uuid::new_v4();
        let job = NewJob::new(user_id, "/tmp/video.mp4", "av1", "svt-av1");
        assert_eq!(job.priority, 50);
        assert!(job.reassembly_enabled);
        assert!(!job.hdr_to_sdr);
    }
}
