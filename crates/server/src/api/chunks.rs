use axum::{
    extract::{Extension, Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use common::types::user::User;
use db::traits::DbBackend;
use serde::Deserialize;
use uuid::Uuid;

use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct ChunkProgressRequest {
    pub progress_pct: f64,
    pub eta_seconds: Option<i64>,
}

pub async fn get_chunk(
    State(state): State<AppState>,
    Path(chunk_id): Path<Uuid>,
) -> impl IntoResponse {
    match state.db.get_chunk(&chunk_id).await {
        Ok(Some(chunk)) => (StatusCode::OK, Json(serde_json::json!(chunk))).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "Chunk not found"}))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": e.to_string()})),
        ).into_response(),
    }
}

pub async fn update_chunk_progress(
    State(state): State<AppState>,
    Path(chunk_id): Path<Uuid>,
    Json(req): Json<ChunkProgressRequest>,
) -> impl IntoResponse {
    match state.db.update_chunk_progress(&chunk_id, req.progress_pct, req.eta_seconds).await {
        Ok(_) => (StatusCode::OK, Json(serde_json::json!({"status": "ok"}))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": e.to_string()})),
        ).into_response(),
    }
}
