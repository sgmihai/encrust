pub mod polling;
pub mod websocket;

use async_trait::async_trait;
use common::{errors::Result, protocol::messages::Message};

/// Abstraction over WebSocket and HTTP polling connection strategies.
#[async_trait]
pub trait ConnectionStrategy: Send + Sync {
    async fn connect(&mut self, server_url: &str, api_key: &str) -> Result<()>;
    async fn send_message(&mut self, msg: &Message) -> Result<()>;
    async fn receive_message(&mut self) -> Result<Option<Message>>;
    async fn disconnect(&mut self) -> Result<()>;
    fn is_connected(&self) -> bool;
}
