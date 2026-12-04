use thiserror::Error;

/// Violations of the domain's business rules.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DomainError {
    #[error("task title cannot be empty")]
    EmptyTitle,
    #[error("task title cannot exceed {max} characters")]
    TitleTooLong { max: usize },
}
