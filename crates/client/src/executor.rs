use common::errors::{AppError, Result};
use std::path::{Path, PathBuf};
use tokio::process::Command;

/// Manages encoder subprocess execution.
pub struct EncoderExecutor;

impl EncoderExecutor {
    /// Run an encoder on a chunk file.
    /// Returns the path to the encoded output.
    pub async fn encode(
        encoder_name: &str,
        input_path: &Path,
        output_path: &Path,
        params: &serde_json::Value,
    ) -> Result<()> {
        let mut cmd = Command::new(encoder_name);
        cmd.arg("-i").arg(input_path);

        // Apply encoder params
        if let Some(obj) = params.as_object() {
            for (key, val) in obj {
                cmd.arg(format!("--{}", key));
                if !val.is_null() {
                    cmd.arg(val.to_string().trim_matches('"'));
                }
            }
        }

        cmd.arg("-o").arg(output_path);

        let status = cmd
            .status()
            .await
            .map_err(|e| AppError::Encoding(format!("Encoder '{}' not found: {}", encoder_name, e)))?;

        if !status.success() {
            return Err(AppError::Encoding(format!(
                "Encoder '{}' failed with exit code: {:?}",
                encoder_name,
                status.code()
            )));
        }

        Ok(())
    }
}
