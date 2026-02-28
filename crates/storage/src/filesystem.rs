use async_trait::async_trait;
use bytes::Bytes;
use common::errors::{AppError, Result};
use tokio::fs;
use uuid::Uuid;

use crate::{
    paths::StoragePaths,
    traits::{StorageBackend, StoragePath},
};

/// Local filesystem storage backend.
pub struct FilesystemStorage {
    paths: StoragePaths,
}

impl FilesystemStorage {
    pub fn new(base_path: impl Into<std::path::PathBuf>) -> Self {
        Self {
            paths: StoragePaths::new(base_path),
        }
    }

    async fn ensure_dir(&self, path: &std::path::Path) -> Result<()> {
        fs::create_dir_all(path)
            .await
            .map_err(|e| AppError::Storage(format!("Failed to create directory: {}", e)))
    }
}

#[async_trait]
impl StorageBackend for FilesystemStorage {
    async fn store_chunk_source(&self, job_id: &Uuid, chunk_id: &Uuid, data: Bytes) -> Result<StoragePath> {
        let dir = self.paths.chunk_source_dir(job_id);
        self.ensure_dir(&dir).await?;
        let path = self.paths.chunk_source_path(job_id, chunk_id);
        fs::write(&path, &data)
            .await
            .map_err(|e| AppError::Storage(format!("Failed to write chunk source: {}", e)))?;
        Ok(StoragePath::new(path.to_string_lossy().to_string()))
    }

    async fn get_chunk_source(&self, path: &StoragePath) -> Result<Bytes> {
        let data = fs::read(path.as_str())
            .await
            .map_err(|e| AppError::Storage(format!("Failed to read chunk source: {}", e)))?;
        Ok(Bytes::from(data))
    }

    async fn store_chunk_result(&self, chunk_id: &Uuid, data: Bytes) -> Result<StoragePath> {
        // For results, we need the job_id — use a flat results directory
        let dir = std::path::PathBuf::from(self.paths.upload_dir()).join("results");
        self.ensure_dir(&dir).await?;
        let path = dir.join(format!("{}.ivf", chunk_id));
        fs::write(&path, &data)
            .await
            .map_err(|e| AppError::Storage(format!("Failed to write chunk result: {}", e)))?;
        Ok(StoragePath::new(path.to_string_lossy().to_string()))
    }

    async fn get_chunk_result(&self, path: &StoragePath) -> Result<Bytes> {
        let data = fs::read(path.as_str())
            .await
            .map_err(|e| AppError::Storage(format!("Failed to read chunk result: {}", e)))?;
        Ok(Bytes::from(data))
    }

    async fn store_final_output(&self, job_id: &Uuid, data: Bytes) -> Result<StoragePath> {
        let dir = self.paths.job_dir(job_id);
        self.ensure_dir(&dir).await?;
        let path = self.paths.final_output_path(job_id);
        fs::write(&path, &data)
            .await
            .map_err(|e| AppError::Storage(format!("Failed to write final output: {}", e)))?;
        Ok(StoragePath::new(path.to_string_lossy().to_string()))
    }

    async fn delete_job_artifacts(&self, job_id: &Uuid) -> Result<()> {
        let dir = self.paths.job_dir(job_id);
        if dir.exists() {
            fs::remove_dir_all(&dir)
                .await
                .map_err(|e| AppError::Storage(format!("Failed to delete job artifacts: {}", e)))?;
        }
        Ok(())
    }

    async fn exists(&self, path: &StoragePath) -> Result<bool> {
        Ok(std::path::Path::new(path.as_str()).exists())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_store_and_retrieve_chunk_source() {
        let tmp = TempDir::new().unwrap();
        let storage = FilesystemStorage::new(tmp.path());

        let job_id = Uuid::new_v4();
        let chunk_id = Uuid::new_v4();
        let data = Bytes::from("fake video data");

        let path = storage.store_chunk_source(&job_id, &chunk_id, data.clone()).await.unwrap();
        let retrieved = storage.get_chunk_source(&path).await.unwrap();
        assert_eq!(data, retrieved);
    }

    #[tokio::test]
    async fn test_delete_job_artifacts() {
        let tmp = TempDir::new().unwrap();
        let storage = FilesystemStorage::new(tmp.path());

        let job_id = Uuid::new_v4();
        let chunk_id = Uuid::new_v4();
        let data = Bytes::from("data");

        let path = storage.store_chunk_source(&job_id, &chunk_id, data).await.unwrap();
        assert!(storage.exists(&path).await.unwrap());

        storage.delete_job_artifacts(&job_id).await.unwrap();
        assert!(!storage.exists(&path).await.unwrap());
    }
}
