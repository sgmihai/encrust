use common::errors::{AppError, Result};
use std::path::{Path, PathBuf};
use tokio::process::Command;

use crate::manifest::ChunkSpec;

/// Extracts physical chunk files from a video using ffmpeg.
pub struct ChunkExtractor {
    pub output_dir: PathBuf,
}

impl ChunkExtractor {
    pub fn new(output_dir: impl Into<PathBuf>) -> Self {
        Self { output_dir: output_dir.into() }
    }

    /// Extract a single chunk from the source video.
    pub async fn extract_chunk(&self, spec: &ChunkSpec, source_path: &Path) -> Result<PathBuf> {
        let output_path = self.output_dir.join(format!("chunk_{:04}.mkv", spec.scene_index));

        let start_s = spec.start_time_ms as f64 / 1000.0;
        let duration_s = spec.duration_ms as f64 / 1000.0;

        let status = Command::new("ffmpeg")
            .args([
                "-y",
                "-ss", &format!("{:.3}", start_s),
                "-i", &source_path.to_string_lossy(),
                "-t", &format!("{:.3}", duration_s),
                "-c", "copy",
                "-avoid_negative_ts", "make_zero",
                &output_path.to_string_lossy(),
            ])
            .status()
            .await
            .map_err(|e| AppError::Encoding(format!("ffmpeg not found: {}", e)))?;

        if !status.success() {
            return Err(AppError::Encoding(format!(
                "ffmpeg failed to extract chunk {} (exit code: {:?})",
                spec.scene_index,
                status.code()
            )));
        }

        Ok(output_path)
    }

    /// Extract all chunks from a manifest.
    pub async fn extract_all(&self, specs: &[ChunkSpec], source_path: &Path) -> Result<Vec<PathBuf>> {
        tokio::fs::create_dir_all(&self.output_dir)
            .await
            .map_err(|e| AppError::Io(e))?;

        let mut paths = Vec::with_capacity(specs.len());
        for spec in specs {
            let path = self.extract_chunk(spec, source_path).await?;
            paths.push(path);
        }
        Ok(paths)
    }
}
