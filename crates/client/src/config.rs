use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientConfig {
    pub server_url: String,
    pub client_id: Uuid,
    pub api_key: String,
    pub hostname: Option<String>,
    pub max_concurrent_chunks: usize,
    pub heartbeat_interval_ms: u64,
    pub work_dir: String,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            server_url: "http://localhost:8080".to_string(),
            client_id: Uuid::new_v4(),
            api_key: String::new(),
            hostname: hostname::get().ok().and_then(|h| h.into_string().ok()),
            max_concurrent_chunks: 2,
            heartbeat_interval_ms: 15000,
            work_dir: "./work".to_string(),
        }
    }
}
