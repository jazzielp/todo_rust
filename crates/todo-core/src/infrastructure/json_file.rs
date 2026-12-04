use std::fs;
use std::io;
use std::path::PathBuf;

use crate::domain::Task;
use crate::ports::{RepoError, TaskRepository};

/// Stores tasks as pretty-printed JSON in a single file.
#[derive(Debug, Clone)]
pub struct JsonFileRepository {
    path: PathBuf,
}

impl JsonFileRepository {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }
}

impl TaskRepository for JsonFileRepository {
    /// A missing file means no tasks have been saved yet.
    fn load(&self) -> Result<Vec<Task>, RepoError> {
        match fs::read_to_string(&self.path) {
            Ok(content) => Ok(serde_json::from_str(&content)?),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(err) => Err(err.into()),
        }
    }

    /// Creates parent directories as needed.
    fn save(&self, tasks: &[Task]) -> Result<(), RepoError> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(tasks)?;
        fs::write(&self.path, json)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::TaskTitle;

    fn task(title: &str) -> Task {
        Task::new(TaskTitle::parse(title).unwrap())
    }

    #[test]
    fn missing_file_loads_as_empty_list() {
        let dir = tempfile::tempdir().unwrap();
        let repo = JsonFileRepository::new(dir.path().join("tasks.json"));
        assert!(repo.load().unwrap().is_empty());
    }

    #[test]
    fn save_then_load_roundtrips_tasks() {
        let dir = tempfile::tempdir().unwrap();
        let repo = JsonFileRepository::new(dir.path().join("tasks.json"));
        let mut done = task("done");
        done.toggle();
        let tasks = vec![task("pending"), done];
        repo.save(&tasks).unwrap();
        assert_eq!(repo.load().unwrap(), tasks);
    }

    #[test]
    fn save_creates_missing_parent_directories() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("deeper").join("tasks.json");
        let repo = JsonFileRepository::new(&path);
        repo.save(&[task("a")]).unwrap();
        assert!(path.exists());
    }

    #[test]
    fn corrupt_file_is_a_format_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tasks.json");
        std::fs::write(&path, "not json").unwrap();
        let repo = JsonFileRepository::new(&path);
        assert!(matches!(repo.load(), Err(RepoError::Format(_))));
    }
}
