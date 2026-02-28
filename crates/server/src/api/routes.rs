use axum::{
    middleware,
    routing::{delete, get, post},
    Router,
};

use crate::{
    api::{
        auth::auth_middleware,
        chunks::{get_chunk, update_chunk_progress},
        clients::{get_client, list_clients, register_client},
        encoders::list_encoders,
        jobs::{abort_job, create_job, get_job, get_job_chunks, list_jobs},
        stream::job_stream,
    },
    state::AppState,
};

pub fn build_router(state: AppState) -> Router {
    let api_v1 = Router::new()
        // Job routes
        .route("/jobs", post(create_job).get(list_jobs))
        .route("/jobs/:job_id", get(get_job).delete(abort_job))
        .route("/jobs/:job_id/chunks", get(get_job_chunks))
        .route("/jobs/:job_id/stream", get(job_stream))
        // Chunk routes
        .route("/chunks/:chunk_id", get(get_chunk))
        .route("/chunks/:chunk_id/progress", post(update_chunk_progress))
        // Client routes
        .route("/clients/register", post(register_client))
        .route("/clients", get(list_clients))
        .route("/clients/:client_id", get(get_client))
        // Encoder routes
        .route("/encoders", get(list_encoders))
        // Apply auth middleware to all API routes
        .layer(middleware::from_fn_with_state(state.clone(), auth_middleware));

    Router::new()
        .nest("/api/v1", api_v1)
        .with_state(state)
}
