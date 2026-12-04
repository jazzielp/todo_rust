use std::sync::Mutex;

use crate::domain::Task;
use crate::ports::{RepoError, TaskRepository};

/// Volatile repository, handy for tests and prototyping.
#[derive(Debug, Default)]
pub struct InMemoryRepository {
    tasks: Mutex<Vec<Task>>,
}

impl InMemoryRepository {
    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<Task>> {
        // A poisoned lock only means another thread panicked mid-write; the data is still usable.
        self.tasks
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl TaskRepository for InMemoryRepository {
    fn load(&self) -> Result<Vec<Task>, RepoError> {
        Ok(self.lock().clone())
    }

    fn save(&self, tasks: &[Task]) -> Result<(), RepoError> {
        *self.lock() = tasks.to_vec();
        Ok(())
    }
}
