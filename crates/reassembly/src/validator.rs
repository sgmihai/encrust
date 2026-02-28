use common::errors::{AppError, Result};
use std::path::Path;
use tokio::process::Command;

/// Validates the output video file.
pub struct OutputValidator;

/// Validation result.
#[derive(Debug, Clone)]
pub struct ValidationResult {
    pub duration_ms: i64,
    pub frame_count: Option<i64>,
    pub is_valid: bool,
    pub issues: Vec<String>,
}

impl OutputValidator {
    /// Validate the output file using ffprobe.
    pub async fn validate(output_path: &Path, expected_duration_ms: Option<i64>) -> Result<ValidationResult> {
        let output = Command::new("ffprobe")
            .args([
                "-v", "quiet",
                "-show_entries", "format=duration",
                "-of", "csv=p=0",
                &output_path.to_string_lossy(),
            ])
            .output()
            .await
            .map_err(|e| AppError::Encoding(format!("ffprobe not found: {}", e)))?;

        if !output.status.success() {
            return Ok(ValidationResult {
                duration_ms: 0,
                frame_count: None,
                is_valid: false,
                issues: vec!["ffprobe failed to read output file".to_string()],
            });
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let duration_s: f64 = stdout.trim().parse().unwrap_or(0.0);
        let duration_ms = (duration_s * 1000.0) as i64;

        let mut issues = Vec::new();

        if let Some(expected) = expected_duration_ms {
            // Allow 5% tolerance
            let tolerance = expected as f64 * 0.05;
            let diff = (duration_ms - expected).abs() as f64;
            if diff > tolerance {
                issues.push(format!(
                    "Duration mismatch: expected {}ms, got {}ms (diff: {}ms)",
                    expected, duration_ms, diff as i64
                ));
            }
        }

        Ok(ValidationResult {
            duration_ms,
            frame_count: None,
            is_valid: issues.is_empty(),
            issues,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validation_result_structure() {
        let result = ValidationResult {
            duration_ms: 30000,
            frame_count: Some(720),
            is_valid: true,
            issues: vec![],
        };
        assert!(result.is_valid);
        assert!(result.issues.is_empty());
    }
}
