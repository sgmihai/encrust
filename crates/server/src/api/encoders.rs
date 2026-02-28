use axum::{
    http::StatusCode,
    response::IntoResponse,
    Json,
};

/// Placeholder for encoder registry endpoints.
pub async fn list_encoders() -> impl IntoResponse {
    (StatusCode::OK, Json(serde_json::json!({"encoders": []}))).into_response()
}
