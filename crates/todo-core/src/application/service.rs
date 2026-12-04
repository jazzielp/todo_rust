use crate::domain::{Task, TaskTitle};
use crate::ports::TaskRepository;

use super::TodoError;

/// Todo use cases. Every mutating operation persists and returns the full updated list.
pub struct TodoService<R: TaskRepository> {
    repo: R,
}

impl<R: TaskRepository> TodoService<R> {
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    pub fn list(&self) -> Result<Vec<Task>, TodoError> {
        Ok(self.repo.load()?)
    }

    pub fn add(&self, title: &str) -> Result<Vec<Task>, TodoError> {
        let title = TaskTitle::parse(title)?;
        self.mutate(|tasks| {
            tasks.push(Task::new(title));
            Ok(())
        })
    }

    pub fn toggle(&self, id: &str) -> Result<Vec<Task>, TodoError> {
        self.mutate(|tasks| {
            find_mut(tasks, id)?.toggle();
            Ok(())
        })
    }

    pub fn rename(&self, id: &str, title: &str) -> Result<Vec<Task>, TodoError> {
        let title = TaskTitle::parse(title)?;
        self.mutate(|tasks| {
            find_mut(tasks, id)?.rename(title);
            Ok(())
        })
    }

    pub fn delete(&self, id: &str) -> Result<Vec<Task>, TodoError> {
        self.mutate(|tasks| {
            let index = tasks
                .iter()
                .position(|task| task.id() == id)
                .ok_or_else(|| TodoError::NotFound(id.to_owned()))?;
            tasks.remove(index);
            Ok(())
        })
    }

    pub fn clear_completed(&self) -> Result<Vec<Task>, TodoError> {
        self.mutate(|tasks| {
            tasks.retain(|task| !task.is_completed());
            Ok(())
        })
    }

    /// Loads the tasks, applies `change`, and persists only if it succeeded.
    fn mutate(
        &self,
        change: impl FnOnce(&mut Vec<Task>) -> Result<(), TodoError>,
    ) -> Result<Vec<Task>, TodoError> {
        let mut tasks = self.repo.load()?;
        change(&mut tasks)?;
        self.repo.save(&tasks)?;
        Ok(tasks)
    }
}

fn find_mut<'a>(tasks: &'a mut [Task], id: &str) -> Result<&'a mut Task, TodoError> {
    tasks
        .iter_mut()
        .find(|task| task.id() == id)
        .ok_or_else(|| TodoError::NotFound(id.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::DomainError;
    use crate::infrastructure::InMemoryRepository;

    fn service() -> TodoService<InMemoryRepository> {
        TodoService::new(InMemoryRepository::default())
    }

    #[test]
    fn list_starts_empty() {
        assert!(service().list().unwrap().is_empty());
    }

    #[test]
    fn add_appends_and_persists_task() {
        let svc = service();
        let tasks = svc.add("  Write tests ").unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].title(), "Write tests");
        assert_eq!(svc.list().unwrap(), tasks);
    }

    #[test]
    fn add_keeps_insertion_order() {
        let svc = service();
        svc.add("first").unwrap();
        let tasks = svc.add("second").unwrap();
        let titles: Vec<_> = tasks.iter().map(Task::title).collect();
        assert_eq!(titles, ["first", "second"]);
    }

    #[test]
    fn add_rejects_invalid_title_without_persisting() {
        let svc = service();
        let err = svc.add("   ").unwrap_err();
        assert!(matches!(
            err,
            TodoError::Validation(DomainError::EmptyTitle)
        ));
        assert!(svc.list().unwrap().is_empty());
    }

    #[test]
    fn toggle_flips_completion() {
        let svc = service();
        let id = svc.add("task").unwrap()[0].id().to_owned();
        assert!(svc.toggle(&id).unwrap()[0].is_completed());
        assert!(!svc.toggle(&id).unwrap()[0].is_completed());
    }

    #[test]
    fn rename_updates_title() {
        let svc = service();
        let id = svc.add("old").unwrap()[0].id().to_owned();
        let tasks = svc.rename(&id, " new ").unwrap();
        assert_eq!(tasks[0].title(), "new");
    }

    #[test]
    fn rename_rejects_invalid_title() {
        let svc = service();
        let id = svc.add("old").unwrap()[0].id().to_owned();
        let err = svc.rename(&id, "").unwrap_err();
        assert!(matches!(
            err,
            TodoError::Validation(DomainError::EmptyTitle)
        ));
        assert_eq!(svc.list().unwrap()[0].title(), "old");
    }

    #[test]
    fn delete_removes_task() {
        let svc = service();
        let id = svc.add("a").unwrap()[0].id().to_owned();
        svc.add("b").unwrap();
        let tasks = svc.delete(&id).unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].title(), "b");
    }

    #[test]
    fn clear_completed_keeps_only_pending_tasks() {
        let svc = service();
        let id = svc.add("done").unwrap()[0].id().to_owned();
        svc.add("pending").unwrap();
        svc.toggle(&id).unwrap();
        let tasks = svc.clear_completed().unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].title(), "pending");
    }

    #[test]
    fn unknown_id_is_not_found_for_every_targeted_operation() {
        let svc = service();
        svc.add("a").unwrap();
        for result in [
            svc.toggle("missing"),
            svc.rename("missing", "x"),
            svc.delete("missing"),
        ] {
            match result {
                Err(TodoError::NotFound(id)) => assert_eq!(id, "missing"),
                other => panic!("expected NotFound, got {other:?}"),
            }
        }
    }

    #[test]
    fn error_serializes_as_message() {
        let err = TodoError::NotFound("42".into());
        assert_eq!(
            serde_json::to_string(&err).unwrap(),
            "\"task not found: 42\""
        );
    }
}
