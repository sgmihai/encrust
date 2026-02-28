use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub storage_base_path: String,
    pub heartbeat_interval_ms: u64,
    pub heartbeat_timeout_ms: u64,
    pub chunk_timeout_ms: u64,
    pub max_concurrent_reassemblies: usize,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: "0.0.0.0".to_string(),
            port: 8080,
            database_url: "sqlite://encrust.db".to_string(),
            storage_base_path: "./data".to_string(),
            heartbeat_interval_ms: 15000,
            heartbeat_timeout_ms: 45000,
            chunk_timeout_ms: 300000, // 5 minutes
            max_concurrent_reassemblies: 4,
        }
    }
}
