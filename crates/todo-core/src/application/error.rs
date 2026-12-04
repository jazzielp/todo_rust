use serde::{Serialize, Serializer};
use thiserror::Error;

use crate::domain::DomainError;
use crate::ports::RepoError;

/// Errors returned by the todo use cases.
#[derive(Debug, Error)]
pub enum TodoError {
    #[error(transparent)]
    Validation(#[from] DomainError),
    #[error("task not found: {0}")]
    NotFound(String),
    #[error(transparent)]
    Repository(#[from] RepoError),
}

/// Serializes as the human-readable message so it can cross the IPC boundary.
impl Serialize for TodoError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}
