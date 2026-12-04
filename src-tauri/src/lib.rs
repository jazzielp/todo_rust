//! Tauri shell: inbound adapters exposing the todo use cases to the frontend.

use std::sync::Mutex;

use tauri::{Manager, State};
use todo_core::{JsonFileRepository, Task, TodoError, TodoService};

type Service = Mutex<TodoService<JsonFileRepository>>;

const STORAGE_FILE: &str = "tasks.json";

/// Runs a use case against the managed service, mapping errors to messages for the UI.
fn with_service(
    state: &State<'_, Service>,
    action: impl FnOnce(&TodoService<JsonFileRepository>) -> Result<Vec<Task>, TodoError>,
) -> Result<Vec<Task>, String> {
    let service = state
        .lock()
        .map_err(|_| "todo service is unavailable".to_string())?;
    action(&service).map_err(|err| err.to_string())
}

#[tauri::command]
fn list_tasks(state: State<'_, Service>) -> Result<Vec<Task>, String> {
    with_service(&state, |service| service.list())
}

#[tauri::command]
fn add_task(state: State<'_, Service>, title: String) -> Result<Vec<Task>, String> {
    with_service(&state, |service| service.add(&title))
}

#[tauri::command]
fn toggle_task(state: State<'_, Service>, id: String) -> Result<Vec<Task>, String> {
    with_service(&state, |service| service.toggle(&id))
}

#[tauri::command]
fn rename_task(state: State<'_, Service>, id: String, title: String) -> Result<Vec<Task>, String> {
    with_service(&state, |service| service.rename(&id, &title))
}

#[tauri::command]
fn delete_task(state: State<'_, Service>, id: String) -> Result<Vec<Task>, String> {
    with_service(&state, |service| service.delete(&id))
}

#[tauri::command]
fn clear_completed(state: State<'_, Service>) -> Result<Vec<Task>, String> {
    with_service(&state, |service| service.clear_completed())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let storage = app.path().app_data_dir()?.join(STORAGE_FILE);
            let service = TodoService::new(JsonFileRepository::new(storage));
            app.manage(Mutex::new(service));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_tasks,
            add_task,
            toggle_task,
            rename_task,
            delete_task,
            clear_completed
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
