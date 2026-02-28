use async_trait::async_trait;
use common::{
    errors::{AppError, Result},
    protocol::messages::Message,
};
use futures::{SinkExt, StreamExt};
use tokio_tungstenite::{connect_async, tungstenite::Message as WsMessage};

use super::ConnectionStrategy;

/// WebSocket-based connection to the server.
pub struct WebSocketConnection {
    ws_sink: Option<futures::stream::SplitSink<
        tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>,
        WsMessage,
    >>,
    ws_stream: Option<futures::stream::SplitStream<
        tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>,
    >>,
}

impl WebSocketConnection {
    pub fn new() -> Self {
        Self { ws_sink: None, ws_stream: None }
    }
}

impl Default for WebSocketConnection {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ConnectionStrategy for WebSocketConnection {
    async fn connect(&mut self, server_url: &str, api_key: &str) -> Result<()> {
        let ws_url = server_url
            .replace("http://", "ws://")
            .replace("https://", "wss://");
        let ws_url = format!("{}/api/v1/ws/client", ws_url);

        let mut request = tokio_tungstenite::tungstenite::client::IntoClientRequest::into_client_request(&ws_url)
            .map_err(|e| AppError::Protocol(format!("Invalid WS URL: {}", e)))?;
        request.headers_mut().insert(
            "Authorization",
            format!("Bearer {}", api_key).parse().unwrap(),
        );

        let (ws_stream, _) = connect_async(request)
            .await
            .map_err(|e| AppError::Protocol(format!("WebSocket connect failed: {}", e)))?;

        let (sink, stream) = ws_stream.split();
        self.ws_sink = Some(sink);
        self.ws_stream = Some(stream);
        Ok(())
    }

    async fn send_message(&mut self, msg: &Message) -> Result<()> {
        let sink = self.ws_sink.as_mut()
            .ok_or_else(|| AppError::Protocol("Not connected".to_string()))?;
        let json = serde_json::to_string(msg)
            .map_err(|e| AppError::Protocol(format!("Serialization failed: {}", e)))?;
        sink.send(WsMessage::Text(json))
            .await
            .map_err(|e| AppError::Protocol(format!("Send failed: {}", e)))?;
        Ok(())
    }

    async fn receive_message(&mut self) -> Result<Option<Message>> {
        let stream = self.ws_stream.as_mut()
            .ok_or_else(|| AppError::Protocol("Not connected".to_string()))?;

        match stream.next().await {
            Some(Ok(WsMessage::Text(text))) => {
                let msg: Message = serde_json::from_str(&text)
                    .map_err(|e| AppError::Protocol(format!("Deserialization failed: {}", e)))?;
                Ok(Some(msg))
            }
            Some(Ok(WsMessage::Close(_))) | None => Ok(None),
            Some(Ok(_)) => Ok(None), // Ignore binary/ping/pong
            Some(Err(e)) => Err(AppError::Protocol(format!("Receive error: {}", e))),
        }
    }

    async fn disconnect(&mut self) -> Result<()> {
        if let Some(mut sink) = self.ws_sink.take() {
            let _ = sink.close().await;
        }
        self.ws_stream = None;
        Ok(())
    }

    fn is_connected(&self) -> bool {
        self.ws_sink.is_some()
    }
}
