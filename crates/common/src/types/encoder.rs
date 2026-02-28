use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncoderInfo {
    pub id: Uuid,
    pub name: String,
    pub version: String,
    pub platform: String,
    pub binary_hash: String,
    pub download_url: Option<String>,
    pub hosted_path: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncoderSpec {
    pub name: String,
    pub version: String,
    pub params: serde_json::Value,
}

impl EncoderSpec {
    pub fn new(name: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            params: serde_json::json!({}),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewEncoder {
    pub name: String,
    pub version: String,
    pub platform: String,
    pub binary_hash: String,
    pub download_url: Option<String>,
    pub hosted_path: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encoder_spec_new() {
        let spec = EncoderSpec::new("svt-av1", "1.8.0");
        assert_eq!(spec.name, "svt-av1");
        assert_eq!(spec.version, "1.8.0");
        assert!(spec.params.is_object());
    }
}
