use sqlx::SqlitePool;
use common::errors::{AppError, Result};

/// Run all pending migrations against the given pool using embedded SQL.
pub async fn run_migrations(pool: &SqlitePool) -> Result<()> {
    // Execute the initial schema directly
    sqlx::query(include_str!("../migrations/001_initial_schema.sql"))
        .execute(pool)
        .await
        .map_err(|e| AppError::Database(format!("Migration failed: {}", e)))?;
    Ok(())
}
