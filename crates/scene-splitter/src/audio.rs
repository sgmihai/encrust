use common::errors::{AppError, Result};
use std::path::{Path, PathBuf};
use tokio::process::Command;

/// Extracts the audio track from a video file.
pub struct AudioExtractor {
    pub output_dir: PathBuf,
}

impl AudioExtractor {
    pub fn new(output_dir: impl Into<PathBuf>) -> Self {
        Self { output_dir: output_dir.into() }
    }

    /// Extract the audio track to a separate file.
    pub async fn extract(&self, source_path: &Path, job_id: &str) -> Result<PathBuf> {
        let output_path = self.output_dir.join(format!("{}_audio.opus", job_id));

        let status = Command::new("ffmpeg")
            .args([
                "-y",
                "-i", &source_path.to_string_lossy(),
                "-vn",
                "-c:a", "libopus",
                "-b:a", "128k",
                &output_path.to_string_lossy(),
            ])
            .status()
            .await
            .map_err(|e| AppError::Encoding(format!("ffmpeg not found: {}", e)))?;

        if !status.success() {
            return Err(AppError::Encoding("ffmpeg failed to extract audio".to_string()));
        }

        Ok(output_path)
    }

    /// Check if a video file has an audio track.
    pub async fn has_audio(source_path: &Path) -> Result<bool> {
        let output = Command::new("ffprobe")
            .args([
                "-v", "quiet",
                "-select_streams", "a:0",
                "-show_entries", "stream=codec_type",
                "-of", "csv=p=0",
                &source_path.to_string_lossy(),
            ])
            .output()
            .await
            .map_err(|e| AppError::Encoding(format!("ffprobe not found: {}", e)))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        Ok(stdout.trim() == "audio")
    }
}
