use std::path::{Path, PathBuf};
use uuid::Uuid;

/// Generates canonical storage paths for jobs and chunks.
pub struct StoragePaths {
    base: PathBuf,
}

impl StoragePaths {
    pub fn new(base: impl Into<PathBuf>) -> Self {
        Self { base: base.into() }
    }

    pub fn job_dir(&self, job_id: &Uuid) -> PathBuf {
        self.base.join("jobs").join(job_id.to_string())
    }

    pub fn chunk_source_dir(&self, job_id: &Uuid) -> PathBuf {
        self.job_dir(job_id).join("sources")
    }

    pub fn chunk_result_dir(&self, job_id: &Uuid) -> PathBuf {
        self.job_dir(job_id).join("results")
    }

    pub fn chunk_source_path(&self, job_id: &Uuid, chunk_id: &Uuid) -> PathBuf {
        self.chunk_source_dir(job_id).join(format!("{}.mkv", chunk_id))
    }

    pub fn chunk_result_path(&self, job_id: &Uuid, chunk_id: &Uuid) -> PathBuf {
        self.chunk_result_dir(job_id).join(format!("{}.ivf", chunk_id))
    }

    pub fn final_output_path(&self, job_id: &Uuid) -> PathBuf {
        self.job_dir(job_id).join("output.mkv")
    }

    pub fn upload_dir(&self) -> PathBuf {
        self.base.join("uploads")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_path_generation() {
        let paths = StoragePaths::new("/data");
        let job_id = Uuid::new_v4();
        let chunk_id = Uuid::new_v4();

        let source = paths.chunk_source_path(&job_id, &chunk_id);
        assert!(source.to_str().unwrap().contains("sources"));
        assert!(source.to_str().unwrap().ends_with(".mkv"));

        let result = paths.chunk_result_path(&job_id, &chunk_id);
        assert!(result.to_str().unwrap().contains("results"));
        assert!(result.to_str().unwrap().ends_with(".ivf"));

        let output = paths.final_output_path(&job_id);
        assert!(output.to_str().unwrap().ends_with("output.mkv"));
    }
}
