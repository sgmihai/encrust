use db::traits::DbBackend;
use tracing::info;

use crate::state::AppState;

/// Bridges the scheduler with the client manager to dispatch chunks.
pub struct ChunkDispatcher {
    state: AppState,
}

impl ChunkDispatcher {
    pub fn new(state: AppState) -> Self {
        Self { state }
    }

    /// Run one dispatch cycle: try to assign pending chunks to available clients.
    pub async fn dispatch_cycle(&self) {
        let clients = match self.state.db.list_clients().await {
            Ok(c) => c,
            Err(e) => {
                tracing::error!("Failed to list clients: {}", e);
                return;
            }
        };

        let online_clients: Vec<_> = clients
            .into_iter()
            .filter(|c| c.is_eligible())
            .collect();

        if online_clients.is_empty() {
            return;
        }

        while let Some(assignment) = self.state.scheduler.try_assign(&online_clients) {
            if let Err(e) = self.state.db.assign_chunk(&assignment.chunk_id, &assignment.client_id).await {
                tracing::error!(
                    chunk_id = %assignment.chunk_id,
                    "Failed to persist chunk assignment: {}",
                    e
                );
            } else {
                info!(
                    chunk_id = %assignment.chunk_id,
                    client_id = %assignment.client_id,
                    "Dispatched chunk to client"
                );
            }
        }
    }
}
