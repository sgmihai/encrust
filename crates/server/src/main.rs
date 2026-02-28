mod api;
mod config;
mod services;
mod state;

use std::net::SocketAddr;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use axum::Router;
use tower_http::services::{ServeDir, ServeFile};

use config::ServerConfig;
use db::SqliteDb;
use scheduler::SchedulerEngine;
use state::AppState;
use storage::FilesystemStorage;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = ServerConfig::default();

    tracing::info!("Starting encrust server on {}:{}", config.host, config.port);

    // Initialize database
    let db = SqliteDb::new(&config.database_url).await?;

    // Run migrations
    db::migrations::run_migrations(db.pool())
        .await
        .map_err(|e| anyhow::anyhow!("{}", e))?;

    // Initialize components
    let scheduler = SchedulerEngine::new();
    let storage = FilesystemStorage::new(&config.storage_base_path);

    let state = AppState::new(db, scheduler, storage, config.clone());

    // Build API router
    let api_router = api::routes::build_router(state);

    // Serve static frontend (SvelteKit build output)
    // Falls back to index.html for SPA client-side routing
    let static_dir = std::env::var("STATIC_DIR").unwrap_or_else(|_| "./web/build".to_string());
    let serve_dir = ServeDir::new(&static_dir)
        .not_found_service(ServeFile::new(format!("{}/index.html", static_dir)));

    let app = Router::new()
        .merge(api_router)
        .fallback_service(serve_dir);

    let addr: SocketAddr = format!("{}:{}", config.host, config.port).parse()?;
    tracing::info!("Listening on http://{}", addr);
    tracing::info!("Serving frontend from: {}", static_dir);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
