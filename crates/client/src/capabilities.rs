use common::types::client::{ClientCapabilities, EncoderRef};
use chrono::Utc;
use uuid::Uuid;

/// Detects hardware capabilities of the current machine.
pub struct CapabilityDetector;

impl CapabilityDetector {
    /// Detect current system capabilities.
    pub fn detect(client_id: Uuid) -> ClientCapabilities {
        let cpu_cores = num_cpus::get_physical() as i32;
        let cpu_threads = num_cpus::get() as i32;

        ClientCapabilities {
            client_id,
            cpu_cores,
            cpu_threads,
            ram_total_mb: Self::total_ram_mb(),
            ram_free_mb: Self::free_ram_mb(),
            cpu_score: 1.0, // Default; could be benchmarked
            gpu_available: false,
            gpu_type: None,
            current_load: 0.0,
            reported_at: Utc::now(),
            available_encoders: vec![],
        }
    }

    fn total_ram_mb() -> i64 {
        // Simple fallback — in production use sysinfo crate
        8192
    }

    fn free_ram_mb() -> i64 {
        4096
    }
}
