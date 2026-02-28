use async_trait::async_trait;
use common::{
    errors::{AppError, Result},
    protocol::messages::Message,
};

use super::ConnectionStrategy;

/// HTTP polling fallback connection strategy.
pub struct PollingConnection {
    server_url: String,
    api_key: String,
    client_id: Option<uuid::Uuid>,
    http: reqwest::Client,
    connected: bool,
}

impl PollingConnection {
    pub fn new() -> Self {
        Self {
            server_url: String::new(),
            api_key: String::new(),
            client_id: None,
            http: reqwest::Client::new(),
            connected: false,
        }
    }
}

impl Default for PollingConnection {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ConnectionStrategy for PollingConnection {
    async fn connect(&mut self, server_url: &str, api_key: &str) -> Result<()> {
        self.server_url = server_url.to_string();
        self.api_key = api_key.to_string();
        self.connected = true;
        Ok(())
    }

    async fn send_message(&mut self, msg: &Message) -> Result<()> {
        // For polling, messages are sent as HTTP POST requests
        let url = format!("{}/api/v1/ws/client/message", self.server_url);
        self.http
            .post(&url)
            .bearer_auth(&self.api_key)
            .json(msg)
            .send()
            .await
            .map_err(|e| AppError::Protocol(format!("HTTP send failed: {}", e)))?;
        Ok(())
    }

    async fn receive_message(&mut self) -> Result<Option<Message>> {
        // Poll for next message
        let client_id = self.client_id
            .ok_or_else(|| AppError::Protocol("No client ID set".to_string()))?;
        let url = format!("{}/api/v1/clients/{}/chunk", self.server_url, client_id);
        let resp = self.http
            .get(&url)
            .bearer_auth(&self.api_key)
            .send()
            .await
            .map_err(|e| AppError::Protocol(format!("HTTP poll failed: {}", e)))?;

        if resp.status() == reqwest::StatusCode::NO_CONTENT {
            return Ok(None);
        }

        let msg: Message = resp.json()
            .await
            .map_err(|e| AppError::Protocol(format!("Deserialization failed: {}", e)))?;
        Ok(Some(msg))
    }

    async fn disconnect(&mut self) -> Result<()> {
        self.connected = false;
        Ok(())
    }

    fn is_connected(&self) -> bool {
        self.connected
    }
}
