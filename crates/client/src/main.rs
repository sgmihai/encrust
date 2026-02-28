mod capabilities;
mod config;
mod connection;
mod executor;

use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use config::ClientConfig;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = ClientConfig::default();

    tracing::info!(
        client_id = %config.client_id,
        server = %config.server_url,
        "Starting encrust client"
    );

    // Detect capabilities
    let caps = capabilities::CapabilityDetector::detect(config.client_id);
    tracing::info!(
        cpu_cores = caps.cpu_cores,
        cpu_threads = caps.cpu_threads,
        "Detected capabilities"
    );

    // In a full implementation, this would:
    // 1. Connect to server via WebSocket
    // 2. Send client_hello + capability_report
    // 3. Receive chunk assignments
    // 4. Execute encoder subprocess
    // 5. Report progress and upload results

    tracing::info!("Client ready (stub implementation)");
    Ok(())
}
