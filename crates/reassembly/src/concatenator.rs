use common::errors::{AppError, Result};
use std::path::{Path, PathBuf};
use tokio::{fs, process::Command};

/// Concatenates encoded video chunks using ffmpeg's concat demuxer.
pub struct Concatenator;

impl Concatenator {
    /// Concatenate a list of chunk files into a single output file.
    /// `chunk_paths` must be in scene order.
    pub async fn concatenate(
        chunk_paths: &[PathBuf],
        output_path: &Path,
        work_dir: &Path,
    ) -> Result<()> {
        if chunk_paths.is_empty() {
            return Err(AppError::Encoding("No chunks to concatenate".to_string()));
        }

        // Write the concat list file
        let list_path = work_dir.join("concat_list.txt");
        let mut list_content = String::new();
        for path in chunk_paths {
            list_content.push_str(&format!("file '{}'\n", path.to_string_lossy()));
        }
        fs::write(&list_path, &list_content)
            .await
            .map_err(|e| AppError::Io(e))?;

        // Run ffmpeg concat
        let status = Command::new("ffmpeg")
            .args([
                "-y",
                "-f", "concat",
                "-safe", "0",
                "-i", &list_path.to_string_lossy(),
                "-c", "copy",
                &output_path.to_string_lossy(),
            ])
            .status()
            .await
            .map_err(|e| AppError::Encoding(format!("ffmpeg not found: {}", e)))?;

        if !status.success() {
            return Err(AppError::Encoding(format!(
                "ffmpeg concat failed (exit code: {:?})",
                status.code()
            )));
        }

        // Clean up list file
        let _ = fs::remove_file(&list_path).await;

        Ok(())
    }
}
