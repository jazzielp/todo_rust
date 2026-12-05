use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::DomainError;

/// A validated task title: trimmed, non-empty and at most [`TaskTitle::MAX_LEN`] characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskTitle(String);

impl TaskTitle {
    pub const MAX_LEN: usize = 200;

    pub fn parse(raw: &str) -> Result<Self, DomainError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(DomainError::EmptyTitle);
        }
        if trimmed.chars().count() > Self::MAX_LEN {
            return Err(DomainError::TitleTooLong { max: Self::MAX_LEN });
        }
        Ok(Self(trimmed.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A single todo item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    id: String,
    title: String,
    completed: bool,
}

impl Task {
    /// Creates a new, not yet completed task with a fresh unique id.
    pub fn new(title: TaskTitle) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            title: title.0,
            completed: false,
        }
    }

    /// Rebuilds a task from previously persisted fields, for storage adapters.
    ///
    /// Like deserialization, this trusts data written by [`Task`] itself and
    /// does not re-validate the title.
    pub(crate) fn restore(id: String, title: String, completed: bool) -> Self {
        Self {
            id,
            title,
            completed,
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn is_completed(&self) -> bool {
        self.completed
    }

    pub fn toggle(&mut self) {
        self.completed = !self.completed;
    }

    pub fn rename(&mut self, title: TaskTitle) {
        self.title = title.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_is_trimmed() {
        let title = TaskTitle::parse("  Buy milk  ").unwrap();
        assert_eq!(title.as_str(), "Buy milk");
    }

    #[test]
    fn empty_or_blank_title_is_rejected() {
        assert_eq!(TaskTitle::parse(""), Err(DomainError::EmptyTitle));
        assert_eq!(TaskTitle::parse("   \t\n"), Err(DomainError::EmptyTitle));
    }

    #[test]
    fn title_at_max_length_is_accepted() {
        let raw = "a".repeat(TaskTitle::MAX_LEN);
        assert!(TaskTitle::parse(&raw).is_ok());
    }

    #[test]
    fn title_over_max_length_is_rejected() {
        let raw = "a".repeat(TaskTitle::MAX_LEN + 1);
        assert_eq!(
            TaskTitle::parse(&raw),
            Err(DomainError::TitleTooLong {
                max: TaskTitle::MAX_LEN
            })
        );
    }

    #[test]
    fn title_length_counts_characters_not_bytes() {
        let raw = "ñ".repeat(TaskTitle::MAX_LEN);
        assert!(TaskTitle::parse(&raw).is_ok());
    }

    #[test]
    fn new_task_is_pending_with_unique_id() {
        let a = Task::new(TaskTitle::parse("A").unwrap());
        let b = Task::new(TaskTitle::parse("B").unwrap());
        assert_eq!(a.title(), "A");
        assert!(!a.is_completed());
        assert!(!a.id().is_empty());
        assert_ne!(a.id(), b.id());
    }

    #[test]
    fn toggle_flips_completion() {
        let mut task = Task::new(TaskTitle::parse("A").unwrap());
        task.toggle();
        assert!(task.is_completed());
        task.toggle();
        assert!(!task.is_completed());
    }

    #[test]
    fn rename_replaces_title() {
        let mut task = Task::new(TaskTitle::parse("A").unwrap());
        task.rename(TaskTitle::parse("B").unwrap());
        assert_eq!(task.title(), "B");
    }
}
