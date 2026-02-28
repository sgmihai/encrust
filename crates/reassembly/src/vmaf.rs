/// VMAF scoring support (feature-gated, not enabled in v1).
/// This module is a placeholder for future VMAF integration.

#[derive(Debug, Clone)]
pub struct VmafScore {
    pub score: f64,
    pub min: f64,
    pub max: f64,
}

/// VMAF scorer (requires libvmaf and ffmpeg with VMAF support).
pub struct VmafScorer;

impl VmafScorer {
    /// Compute VMAF score between reference and distorted video.
    /// Returns None if VMAF is not available.
    pub async fn score(
        _reference_path: &std::path::Path,
        _distorted_path: &std::path::Path,
    ) -> Option<VmafScore> {
        // VMAF scoring requires ffmpeg compiled with libvmaf.
        // This is a placeholder for v2 implementation.
        tracing::warn!("VMAF scoring is not implemented in v1");
        None
    }
}
