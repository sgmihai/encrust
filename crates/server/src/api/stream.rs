use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Sse},
    Json,
};
use db::traits::DbBackend;
use futures::stream::{self, Stream};
use std::convert::Infallible;
use std::time::Duration;
use uuid::Uuid;

use crate::state::AppState;

/// SSE event for job progress.
#[derive(serde::Serialize)]
struct JobProgressEvent {
    job_id: Uuid,
    status: String,
    completed_chunks: i32,
    total_chunks: i32,
    progress_pct: f64,
}

/// SSE stream for a specific job's progress.
pub async fn job_stream(
    State(state): State<AppState>,
    Path(job_id): Path<Uuid>,
) -> impl IntoResponse {
    let stream = stream::unfold(state, move |state| async move {
        tokio::time::sleep(Duration::from_secs(2)).await;

        match state.db.get_job(&job_id).await {
            Ok(Some(job)) => {
                let progress_pct = if job.total_chunks > 0 {
                    (job.completed_chunks as f64 / job.total_chunks as f64) * 100.0
                } else {
                    0.0
                };

                let event = axum::response::sse::Event::default()
                    .event("job_progress")
                    .data(serde_json::to_string(&serde_json::json!({
                        "job_id": job.id,
                        "status": job.status.to_string(),
                        "completed_chunks": job.completed_chunks,
                        "total_chunks": job.total_chunks,
                        "progress_pct": progress_pct,
                    })).unwrap_or_default());

                Some((Ok::<_, Infallible>(event), state))
            }
            _ => None,
        }
    });

    Sse::new(stream).keep_alive(
        axum::response::sse::KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text("ping"),
    )
}
