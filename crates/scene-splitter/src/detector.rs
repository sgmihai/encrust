use common::errors::{AppError, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;
use tokio::process::Command;

/// A detected scene change point.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenePoint {
    /// Time in milliseconds
    pub time_ms: i64,
    /// Scene index (0-based)
    pub index: usize,
}

/// Detects scene changes in a video file using ffprobe.
pub struct SceneDetector {
    /// Minimum scene duration in milliseconds
    pub min_scene_duration_ms: i64,
    /// Scene change threshold (0.0 - 1.0)
    pub threshold: f64,
}

impl Default for SceneDetector {
    fn default() -> Self {
        Self {
            min_scene_duration_ms: 2000,
            threshold: 0.4,
        }
    }
}

impl SceneDetector {
    pub fn new(min_scene_duration_ms: i64, threshold: f64) -> Self {
        Self { min_scene_duration_ms, threshold }
    }

    /// Detect scene changes using ffprobe's scene detection filter.
    /// Returns a list of scene change timestamps in milliseconds.
    pub async fn detect(&self, video_path: &Path) -> Result<Vec<ScenePoint>> {
        let output = Command::new("ffprobe")
            .args([
                "-v", "quiet",
                "-show_frames",
                "-select_streams", "v:0",
                "-of", "json",
                "-f", "lavfi",
                &format!(
                    "movie={},select=gt(scene\\,{})",
                    video_path.to_string_lossy(),
                    self.threshold
                ),
            ])
            .output()
            .await
            .map_err(|e| AppError::Encoding(format!("ffprobe not found or failed: {}", e)))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(AppError::Encoding(format!("ffprobe failed: {}", stderr)));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        self.parse_ffprobe_output(&stdout)
    }

    /// Parse ffprobe JSON output to extract scene timestamps.
    fn parse_ffprobe_output(&self, json: &str) -> Result<Vec<ScenePoint>> {
        #[derive(Deserialize)]
        struct Frame {
            best_effort_timestamp_time: Option<String>,
            pkt_pts_time: Option<String>,
        }
        #[derive(Deserialize)]
        struct Output {
            frames: Vec<Frame>,
        }

        let parsed: Output = serde_json::from_str(json)
            .map_err(|e| AppError::Encoding(format!("Failed to parse ffprobe output: {}", e)))?;

        let mut scenes = Vec::new();
        let mut last_time_ms = 0i64;

        for (i, frame) in parsed.frames.iter().enumerate() {
            let time_str = frame.best_effort_timestamp_time
                .as_deref()
                .or(frame.pkt_pts_time.as_deref())
                .unwrap_or("0");

            let time_s: f64 = time_str.parse().unwrap_or(0.0);
            let time_ms = (time_s * 1000.0) as i64;

            if time_ms - last_time_ms >= self.min_scene_duration_ms {
                scenes.push(ScenePoint { time_ms, index: i });
                last_time_ms = time_ms;
            }
        }

        Ok(scenes)
    }

    /// Create a uniform split (fallback when ffprobe is unavailable).
    pub fn uniform_split(&self, duration_ms: i64, chunk_duration_ms: i64) -> Vec<ScenePoint> {
        let mut scenes = Vec::new();
        let mut time_ms = 0i64;
        let mut index = 0;

        while time_ms < duration_ms {
            scenes.push(ScenePoint { time_ms, index });
            time_ms += chunk_duration_ms;
            index += 1;
        }

        scenes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_uniform_split() {
        let detector = SceneDetector::default();
        let scenes = detector.uniform_split(30000, 5000);
        assert_eq!(scenes.len(), 6);
        assert_eq!(scenes[0].time_ms, 0);
        assert_eq!(scenes[1].time_ms, 5000);
        assert_eq!(scenes[5].time_ms, 25000);
    }

    #[test]
    fn test_uniform_split_partial_last() {
        let detector = SceneDetector::default();
        let scenes = detector.uniform_split(12000, 5000);
        // 0, 5000, 10000 → 3 scenes
        assert_eq!(scenes.len(), 3);
    }
}
