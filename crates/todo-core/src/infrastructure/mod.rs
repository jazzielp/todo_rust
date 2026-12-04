//! Adapters implementing the [`crate::ports::TaskRepository`] port.

mod in_memory;
mod json_file;

pub use in_memory::InMemoryRepository;
pub use json_file::JsonFileRepository;
