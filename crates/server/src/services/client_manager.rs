use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

use common::types::client::ClientInfo;

/// Manages connected client state in memory.
#[derive(Default)]
pub struct ClientManager {
    clients: RwLock<HashMap<Uuid, ClientInfo>>,
}

impl ClientManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn register(&self, client: ClientInfo) {
        self.clients.write().await.insert(client.id, client);
    }

    pub async fn remove(&self, client_id: &Uuid) {
        self.clients.write().await.remove(client_id);
    }

    pub async fn get_all(&self) -> Vec<ClientInfo> {
        self.clients.read().await.values().cloned().collect()
    }

    pub async fn get(&self, client_id: &Uuid) -> Option<ClientInfo> {
        self.clients.read().await.get(client_id).cloned()
    }

    pub async fn count(&self) -> usize {
        self.clients.read().await.len()
    }
}
