use axum::{
    extract::{Extension, Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use common::types::{
    job::{JobFilter, JobStatus, NewJob, SourceType},
    user::User,
};
use db::traits::DbBackend;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct CreateJobRequest {
    pub source_path: String,
    pub codec: String,
    pub encoder_name: String,
    pub encoder_params: Option<serde_json::Value>,
    pub priority: Option<i32>,
    pub resolution: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ListJobsQuery {
    pub status: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

pub async fn create_job(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(req): Json<CreateJobRequest>,
) -> impl IntoResponse {
    let mut new_job = NewJob::new(user.id, &req.source_path, &req.codec, &req.encoder_name);
    if let Some(params) = req.encoder_params {
        new_job.encoder_params = params;
    }
    if let Some(priority) = req.priority {
        new_job.priority = priority.clamp(0, 100);
    }
    new_job.resolution = req.resolution;

    match state.db.create_job(&new_job).await {
        Ok(job) => (StatusCode::CREATED, Json(serde_json::json!(job))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": e.to_string()})),
        ).into_response(),
    }
}

pub async fn get_job(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(job_id): Path<Uuid>,
) -> impl IntoResponse {
    match state.db.get_job(&job_id).await {
        Ok(Some(job)) if job.user_id == user.id => {
            (StatusCode::OK, Json(serde_json::json!(job))).into_response()
        }
        Ok(Some(_)) => (StatusCode::FORBIDDEN, Json(serde_json::json!({"error": "Forbidden"}))).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "Job not found"}))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": e.to_string()})),
        ).into_response(),
    }
}

pub async fn list_jobs(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Query(query): Query<ListJobsQuery>,
) -> impl IntoResponse {
    let status = query.status.as_deref().and_then(|s| s.parse().ok());
    let filter = JobFilter {
        user_id: Some(user.id),
        status,
        limit: query.limit,
        offset: query.offset,
    };

    match state.db.list_jobs(&filter).await {
        Ok(jobs) => (StatusCode::OK, Json(serde_json::json!(jobs))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": e.to_string()})),
        ).into_response(),
    }
}

pub async fn abort_job(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(job_id): Path<Uuid>,
) -> impl IntoResponse {
    match state.db.get_job(&job_id).await {
        Ok(Some(job)) if job.user_id == user.id => {
            state.scheduler.abort_job(&job_id);
            match state.db.update_job_status(&job_id, JobStatus::Aborted).await {
                Ok(_) => (StatusCode::OK, Json(serde_json::json!({"status": "aborted"}))).into_response(),
                Err(e) => (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(serde_json::json!({"error": e.to_string()})),
                ).into_response(),
            }
        }
        Ok(Some(_)) => (StatusCode::FORBIDDEN, Json(serde_json::json!({"error": "Forbidden"}))).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "Job not found"}))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": e.to_string()})),
        ).into_response(),
    }
}

pub async fn get_job_chunks(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(job_id): Path<Uuid>,
) -> impl IntoResponse {
    match state.db.get_job(&job_id).await {
        Ok(Some(job)) if job.user_id == user.id => {
            match state.db.get_chunks_for_job(&job_id).await {
                Ok(chunks) => (StatusCode::OK, Json(serde_json::json!(chunks))).into_response(),
                Err(e) => (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(serde_json::json!({"error": e.to_string()})),
                ).into_response(),
            }
        }
        Ok(Some(_)) => (StatusCode::FORBIDDEN, Json(serde_json::json!({"error": "Forbidden"}))).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "Job not found"}))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": e.to_string()})),
        ).into_response(),
    }
}
