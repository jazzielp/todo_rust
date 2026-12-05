//! Todo domain, application service and storage adapters.
//!
//! The crate follows a hexagonal layout:
//! - [`domain`]: entities, value objects and business rules.
//! - [`ports`]: interfaces the application needs from the outside world.
//! - [`application`]: use cases orchestrating the domain through the ports.
//! - [`infrastructure`]: concrete adapters implementing the ports.

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod ports;

pub use application::{TodoError, TodoService};
pub use domain::{DomainError, Task, TaskTitle};
pub use infrastructure::{InMemoryRepository, JsonFileRepository, SqliteRepository};
pub use ports::{RepoError, TaskRepository};
