use axum::{
    extract::{Extension, Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use common::types::{client::NewClient, user::User};
use db::traits::DbBackend;
use serde::Deserialize;
use uuid::Uuid;

use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct RegisterClientRequest {
    pub client_id: Option<Uuid>,
    pub hostname: Option<String>,
    pub api_key: String,
}

pub async fn register_client(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(req): Json<RegisterClientRequest>,
) -> impl IntoResponse {
    let client_id = req.client_id.unwrap_or_else(Uuid::new_v4);
    let new_client = NewClient {
        id: client_id,
        user_id: user.id,
        api_key_hash: req.api_key, // In production, hash this
        hostname: req.hostname,
    };

    match state.db.register_client(&new_client).await {
        Ok(client) => (StatusCode::CREATED, Json(serde_json::json!(client))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": e.to_string()})),
        ).into_response(),
    }
}

pub async fn get_client(
    State(state): State<AppState>,
    Path(client_id): Path<Uuid>,
) -> impl IntoResponse {
    match state.db.get_client(&client_id).await {
        Ok(Some(client)) => (StatusCode::OK, Json(serde_json::json!(client))).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "Client not found"}))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": e.to_string()})),
        ).into_response(),
    }
}

pub async fn list_clients(
    State(state): State<AppState>,
) -> impl IntoResponse {
    match state.db.list_clients().await {
        Ok(clients) => (StatusCode::OK, Json(serde_json::json!(clients))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": e.to_string()})),
        ).into_response(),
    }
}
