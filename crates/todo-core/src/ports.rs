//! Outbound ports: what the application needs from the outside world.

use thiserror::Error;

use crate::domain::Task;

/// Failures raised by storage adapters.
#[derive(Debug, Error)]
pub enum RepoError {
    #[error("storage I/O failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("stored data is invalid: {0}")]
    Format(#[from] serde_json::Error),
    #[error("database operation failed: {0}")]
    Database(#[from] rusqlite::Error),
}

/// Persistence port for the task collection.
pub trait TaskRepository {
    fn load(&self) -> Result<Vec<Task>, RepoError>;
    fn save(&self, tasks: &[Task]) -> Result<(), RepoError>;
}
