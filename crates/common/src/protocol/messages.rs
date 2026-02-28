use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::types::client::{ClientCapabilities, EncoderRef};
use crate::types::chunk::ChunkType;

/// All WebSocket messages use this envelope.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub protocol_version: String,
    pub message_id: Uuid,
    pub timestamp: DateTime<Utc>,
    #[serde(rename = "type")]
    pub message_type: MessageType,
    pub payload: MessagePayload,
}

impl Message {
    pub fn new(message_type: MessageType, payload: MessagePayload) -> Self {
        Self {
            protocol_version: crate::protocol::version::PROTOCOL_VERSION.to_string(),
            message_id: Uuid::new_v4(),
            timestamp: Utc::now(),
            message_type,
            payload,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageType {
    ClientHello,
    ServerHello,
    CapabilityReport,
    CapabilityAck,
    ChunkAssignment,
    ChunkAccepted,
    ChunkRejected,
    ChunkProgress,
    ChunkComplete,
    ChunkFailed,
    ChunkAbort,
    Heartbeat,
    HeartbeatAck,
    EncoderRequired,
    EncoderAvailable,
    Disconnect,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MessagePayload {
    ClientHello(ClientHelloPayload),
    ServerHello(ServerHelloPayload),
    CapabilityReport(CapabilityReportPayload),
    CapabilityAck(CapabilityAckPayload),
    ChunkAssignment(ChunkAssignmentPayload),
    ChunkAccepted(ChunkAcceptedPayload),
    ChunkRejected(ChunkRejectedPayload),
    ChunkProgress(ChunkProgressPayload),
    ChunkComplete(ChunkCompletePayload),
    ChunkFailed(ChunkFailedPayload),
    ChunkAbort(ChunkAbortPayload),
    Heartbeat(HeartbeatPayload),
    HeartbeatAck(HeartbeatAckPayload),
    EncoderRequired(EncoderRequiredPayload),
    EncoderAvailable(EncoderAvailablePayload),
    Disconnect(DisconnectPayload),
}

// ── Payload types ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientHelloPayload {
    pub client_id: Uuid,
    pub api_key: String,
    pub supported_versions: Vec<String>,
    pub client_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerHelloPayload {
    pub negotiated_version: String,
    pub server_version: String,
    pub session_token: String,
    pub heartbeat_interval_ms: u64,
    pub heartbeat_timeout_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilityReportPayload {
    pub client_id: Uuid,
    pub cpu_cores: i32,
    pub cpu_threads: i32,
    pub ram_total_mb: i64,
    pub ram_free_mb: i64,
    pub cpu_score: f64,
    pub gpu_available: bool,
    pub gpu_type: Option<String>,
    pub current_load: f64,
    pub available_encoders: Vec<EncoderRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilityAckPayload {
    pub client_id: Uuid,
    pub accepted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkAssignmentPayload {
    pub chunk_id: Uuid,
    pub job_id: Uuid,
    pub scene_index: i32,
    pub chunk_type: ChunkType,
    pub source_url: String,
    pub start_time_ms: i64,
    pub duration_ms: i64,
    pub encoder_name: String,
    pub encoder_version: String,
    pub encoder_params: serde_json::Value,
    pub output_format: String,
    pub expected_duration_ms: Option<i64>,
    pub priority: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkAcceptedPayload {
    pub chunk_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkRejectedPayload {
    pub chunk_id: Uuid,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkProgressPayload {
    pub chunk_id: Uuid,
    pub progress_pct: f64,
    pub fps_current: Option<f64>,
    pub frames_done: Option<i64>,
    pub frames_total: Option<i64>,
    pub eta_seconds: Option<i64>,
    pub encoder_stderr_tail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkCompletePayload {
    pub chunk_id: Uuid,
    pub output_hash: String,
    pub output_size_bytes: i64,
    pub frames_encoded: i64,
    pub wall_time_ms: i64,
    pub cpu_time_ms: Option<i64>,
    pub fps_average: Option<f64>,
    pub upload_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkFailedPayload {
    pub chunk_id: Uuid,
    pub error: String,
    pub exit_code: Option<i32>,
    pub stderr_tail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkAbortPayload {
    pub chunk_id: Uuid,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeartbeatPayload {
    pub client_id: Uuid,
    pub current_load: f64,
    pub active_chunks: Vec<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeartbeatAckPayload {
    pub server_time: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncoderRequiredPayload {
    pub encoder_name: String,
    pub encoder_version: String,
    pub download_url: String,
    pub expected_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncoderAvailablePayload {
    pub encoder_name: String,
    pub encoder_version: String,
    pub verified_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisconnectPayload {
    pub reason: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_message_serialization() {
        let msg = Message::new(
            MessageType::Heartbeat,
            MessagePayload::Heartbeat(HeartbeatPayload {
                client_id: Uuid::new_v4(),
                current_load: 0.42,
                active_chunks: vec![],
            }),
        );
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("heartbeat"));
        assert!(json.contains("0.42"));
    }

    #[test]
    fn test_message_type_serde() {
        let t = MessageType::ChunkAssignment;
        let s = serde_json::to_string(&t).unwrap();
        assert_eq!(s, "\"chunk_assignment\"");
        let parsed: MessageType = serde_json::from_str(&s).unwrap();
        assert_eq!(parsed, MessageType::ChunkAssignment);
    }
}
