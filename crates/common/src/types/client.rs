use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClientStatus {
    Online,
    Offline,
    Unstable,
    Banned,
}

impl std::fmt::Display for ClientStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Online => "online",
            Self::Offline => "offline",
            Self::Unstable => "unstable",
            Self::Banned => "banned",
        };
        write!(f, "{}", s)
    }
}

impl std::str::FromStr for ClientStatus {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "online" => Ok(Self::Online),
            "offline" => Ok(Self::Offline),
            "unstable" => Ok(Self::Unstable),
            "banned" => Ok(Self::Banned),
            other => Err(format!("Unknown client status: {}", other)),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientInfo {
    pub id: Uuid,
    pub user_id: Uuid,
    pub hostname: Option<String>,
    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
    pub status: ClientStatus,
    pub trust_score: f64,
    pub total_chunks: i64,
    pub failed_chunks: i64,
    /// Cached capabilities (may be None if not yet reported)
    pub capabilities: Option<ClientCapabilities>,
}

impl ClientInfo {
    /// Returns the trust tier based on the trust score.
    pub fn trust_tier(&self) -> TrustTier {
        TrustTier::from_score(self.trust_score)
    }

    /// Returns true if the client is eligible to receive new chunk assignments.
    pub fn is_eligible(&self) -> bool {
        self.status == ClientStatus::Online && self.trust_score >= 0.3
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrustTier {
    Trusted,
    Reliable,
    Cautious,
    Probation,
    Suspended,
}

impl TrustTier {
    pub fn from_score(score: f64) -> Self {
        if score >= 0.9 {
            Self::Trusted
        } else if score >= 0.7 {
            Self::Reliable
        } else if score >= 0.5 {
            Self::Cautious
        } else if score >= 0.3 {
            Self::Probation
        } else {
            Self::Suspended
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientCapabilities {
    pub client_id: Uuid,
    pub cpu_cores: i32,
    pub cpu_threads: i32,
    pub ram_total_mb: i64,
    pub ram_free_mb: i64,
    pub cpu_score: f64,
    pub gpu_available: bool,
    pub gpu_type: Option<String>,
    pub current_load: f64,
    pub reported_at: DateTime<Utc>,
    pub available_encoders: Vec<EncoderRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncoderRef {
    pub name: String,
    pub version: String,
    pub hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewClient {
    pub id: Uuid,
    pub user_id: Uuid,
    pub api_key_hash: String,
    pub hostname: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trust_tier_boundaries() {
        assert_eq!(TrustTier::from_score(1.0), TrustTier::Trusted);
        assert_eq!(TrustTier::from_score(0.9), TrustTier::Trusted);
        assert_eq!(TrustTier::from_score(0.89), TrustTier::Reliable);
        assert_eq!(TrustTier::from_score(0.7), TrustTier::Reliable);
        assert_eq!(TrustTier::from_score(0.69), TrustTier::Cautious);
        assert_eq!(TrustTier::from_score(0.5), TrustTier::Cautious);
        assert_eq!(TrustTier::from_score(0.49), TrustTier::Probation);
        assert_eq!(TrustTier::from_score(0.3), TrustTier::Probation);
        assert_eq!(TrustTier::from_score(0.29), TrustTier::Suspended);
        assert_eq!(TrustTier::from_score(0.0), TrustTier::Suspended);
    }

    #[test]
    fn test_client_status_roundtrip() {
        for status in [
            ClientStatus::Online,
            ClientStatus::Offline,
            ClientStatus::Unstable,
            ClientStatus::Banned,
        ] {
            let s = status.to_string();
            let parsed: ClientStatus = s.parse().unwrap();
            assert_eq!(status, parsed);
        }
    }

    #[test]
    fn test_client_eligibility() {
        let now = Utc::now();
        let mut client = ClientInfo {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            hostname: None,
            first_seen: now,
            last_seen: now,
            status: ClientStatus::Online,
            trust_score: 1.0,
            total_chunks: 0,
            failed_chunks: 0,
            capabilities: None,
        };
        assert!(client.is_eligible());

        client.trust_score = 0.2;
        assert!(!client.is_eligible());

        client.trust_score = 1.0;
        client.status = ClientStatus::Offline;
        assert!(!client.is_eligible());
    }
}
