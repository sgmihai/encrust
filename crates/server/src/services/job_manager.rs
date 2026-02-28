use common::types::job::{Job, JobStatus, NewJob};
use db::traits::DbBackend;
use std::sync::Arc;
use uuid::Uuid;

use crate::state::AppState;

/// Manages job lifecycle: creation, status transitions, completion.
pub struct JobManager {
    state: AppState,
}

impl JobManager {
    pub fn new(state: AppState) -> Self {
        Self { state }
    }

    pub async fn create_job(&self, new_job: &NewJob) -> common::errors::Result<Job> {
        let job = self.state.db.create_job(new_job).await?;
        tracing::info!(job_id = %job.id, "Created job");
        Ok(job)
    }

    pub async fn transition_to_encoding(&self, job_id: &Uuid) -> common::errors::Result<()> {
        self.state.db.update_job_status(job_id, JobStatus::Encoding).await?;
        tracing::info!(job_id = %job_id, "Job transitioned to encoding");
        Ok(())
    }

    pub async fn mark_complete(&self, job_id: &Uuid) -> common::errors::Result<()> {
        self.state.db.update_job_status(job_id, JobStatus::Complete).await?;
        tracing::info!(job_id = %job_id, "Job completed");
        Ok(())
    }

    pub async fn mark_failed(&self, job_id: &Uuid, error: &str) -> common::errors::Result<()> {
        self.state.db.update_job_status(job_id, JobStatus::Failed).await?;
        tracing::error!(job_id = %job_id, error = error, "Job failed");
        Ok(())
    }
}
