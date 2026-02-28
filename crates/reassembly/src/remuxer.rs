use common::errors::{AppError, Result};
use std::path::Path;
use tokio::process::Command;

/// Remuxes video and audio tracks into a final container.
pub struct Remuxer;

impl Remuxer {
    /// Mux a video file and an audio file into a single output.
    pub async fn mux(video_path: &Path, audio_path: &Path, output_path: &Path) -> Result<()> {
        let status = Command::new("ffmpeg")
            .args([
                "-y",
                "-i", &video_path.to_string_lossy(),
                "-i", &audio_path.to_string_lossy(),
                "-c", "copy",
                "-map", "0:v:0",
                "-map", "1:a:0",
                &output_path.to_string_lossy(),
            ])
            .status()
            .await
            .map_err(|e| AppError::Encoding(format!("ffmpeg not found: {}", e)))?;

        if !status.success() {
            return Err(AppError::Encoding(format!(
                "ffmpeg remux failed (exit code: {:?})",
                status.code()
            )));
        }

        Ok(())
    }
}
