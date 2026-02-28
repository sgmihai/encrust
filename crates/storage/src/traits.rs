use async_trait::async_trait;
use bytes::Bytes;
use common::errors::Result;
use uuid::Uuid;

/// A canonical storage path.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct StoragePath(pub String);

impl StoragePath {
    pub fn new(path: impl Into<String>) -> Self {
        Self(path.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for StoragePath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Storage backend abstraction.
#[async_trait]
pub trait StorageBackend: Send + Sync + 'static {
    /// Store a source chunk file.
    async fn store_chunk_source(&self, job_id: &Uuid, chunk_id: &Uuid, data: Bytes) -> Result<StoragePath>;

    /// Retrieve a source chunk file as bytes.
    async fn get_chunk_source(&self, path: &StoragePath) -> Result<Bytes>;

    /// Store an encoded chunk result.
    async fn store_chunk_result(&self, chunk_id: &Uuid, data: Bytes) -> Result<StoragePath>;

    /// Retrieve an encoded chunk result.
    async fn get_chunk_result(&self, path: &StoragePath) -> Result<Bytes>;

    /// Store the final assembled output.
    async fn store_final_output(&self, job_id: &Uuid, data: Bytes) -> Result<StoragePath>;

    /// Delete all artifacts for a job.
    async fn delete_job_artifacts(&self, job_id: &Uuid) -> Result<()>;

    /// Check if a path exists.
    async fn exists(&self, path: &StoragePath) -> Result<bool>;
}
