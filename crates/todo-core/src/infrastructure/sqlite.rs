use std::fs;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use rusqlite::{Connection, params};

use crate::domain::Task;
use crate::ports::{RepoError, TaskRepository};

/// Stores tasks as rows of a single `tasks` table in a SQLite database file.
///
/// The connection is guarded by a [`Mutex`] because the port works on `&self`.
#[derive(Debug)]
pub struct SqliteRepository {
    conn: Mutex<Connection>,
}

impl SqliteRepository {
    /// Opens (or creates) the database at `path`, creating parent directories
    /// and the schema as needed.
    pub fn new(path: impl AsRef<Path>) -> Result<Self, RepoError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS tasks (
                position  INTEGER NOT NULL,
                id        TEXT PRIMARY KEY,
                title     TEXT NOT NULL,
                completed INTEGER NOT NULL
            );",
        )?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    /// A poisoned lock is recovered: an interrupted transaction is rolled back
    /// when dropped, so the connection is still consistent.
    fn connection(&self) -> MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl TaskRepository for SqliteRepository {
    /// Returns tasks in the order they were saved.
    fn load(&self) -> Result<Vec<Task>, RepoError> {
        let conn = self.connection();
        let mut stmt = conn.prepare("SELECT id, title, completed FROM tasks ORDER BY position")?;
        let rows = stmt.query_map([], |row| {
            Ok(Task::restore(row.get(0)?, row.get(1)?, row.get(2)?))
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Replaces every stored task inside a single transaction.
    fn save(&self, tasks: &[Task]) -> Result<(), RepoError> {
        let mut conn = self.connection();
        let tx = conn.transaction()?;
        tx.execute("DELETE FROM tasks", [])?;
        {
            let mut insert = tx.prepare(
                "INSERT INTO tasks (position, id, title, completed) VALUES (?1, ?2, ?3, ?4)",
            )?;
            for (position, task) in tasks.iter().enumerate() {
                insert.execute(params![
                    position as i64,
                    task.id(),
                    task.title(),
                    task.is_completed()
                ])?;
            }
        }
        tx.commit()?;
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

    fn repo_in(dir: &tempfile::TempDir) -> SqliteRepository {
        SqliteRepository::new(dir.path().join("tasks.db")).unwrap()
    }

    #[test]
    fn empty_database_loads_as_empty_list() {
        let dir = tempfile::tempdir().unwrap();
        assert!(repo_in(&dir).load().unwrap().is_empty());
    }

    #[test]
    fn save_then_load_roundtrips_tasks_in_order() {
        let dir = tempfile::tempdir().unwrap();
        let repo = repo_in(&dir);
        let mut done = task("done");
        done.toggle();
        let tasks = vec![task("zeta"), done, task("alpha")];
        repo.save(&tasks).unwrap();
        assert_eq!(repo.load().unwrap(), tasks);
    }

    #[test]
    fn data_survives_reopening_the_database() {
        let dir = tempfile::tempdir().unwrap();
        let tasks = vec![task("a"), task("b")];
        repo_in(&dir).save(&tasks).unwrap();
        assert_eq!(repo_in(&dir).load().unwrap(), tasks);
    }

    #[test]
    fn save_replaces_previous_rows() {
        let dir = tempfile::tempdir().unwrap();
        let repo = repo_in(&dir);
        repo.save(&[task("old one"), task("old two")]).unwrap();
        let kept = vec![task("new")];
        repo.save(&kept).unwrap();
        assert_eq!(repo.load().unwrap(), kept);
    }

    #[test]
    fn sql_in_title_is_stored_verbatim() {
        let dir = tempfile::tempdir().unwrap();
        let repo = repo_in(&dir);
        let hostile = "x'); DROP TABLE tasks; --";
        repo.save(&[task(hostile)]).unwrap();
        let loaded = repo.load().unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].title(), hostile);
        // The table must still exist and accept writes.
        repo.save(&[task("after")]).unwrap();
        assert_eq!(repo.load().unwrap()[0].title(), "after");
    }

    #[test]
    fn new_creates_missing_parent_directories() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("deeper").join("tasks.db");
        let repo = SqliteRepository::new(&path).unwrap();
        repo.save(&[task("a")]).unwrap();
        assert!(path.exists());
    }
}
