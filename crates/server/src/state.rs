use std::sync::Arc;
use tokio::sync::RwLock;

use db::SqliteDb;
use scheduler::SchedulerEngine;
use storage::FilesystemStorage;

use crate::config::ServerConfig;

/// Shared application state, wrapped in Arc for cheap cloning.
#[derive(Clone)]
pub struct AppState {
    pub db: Arc<SqliteDb>,
    pub scheduler: Arc<SchedulerEngine>,
    pub storage: Arc<FilesystemStorage>,
    pub config: Arc<ServerConfig>,
}

impl AppState {
    pub fn new(
        db: SqliteDb,
        scheduler: SchedulerEngine,
        storage: FilesystemStorage,
        config: ServerConfig,
    ) -> Self {
        Self {
            db: Arc::new(db),
            scheduler: Arc::new(scheduler),
            storage: Arc::new(storage),
            config: Arc::new(config),
        }
    }
}
