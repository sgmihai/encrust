use uuid::Uuid;

/// Represents a completed chunk-to-client assignment decision.
#[derive(Debug, Clone)]
pub struct Assignment {
    pub chunk_id: Uuid,
    pub job_id: Uuid,
    pub client_id: Uuid,
}

impl Assignment {
    pub fn new(chunk_id: Uuid, job_id: Uuid, client_id: Uuid) -> Self {
        Self { chunk_id, job_id, client_id }
    }
}
