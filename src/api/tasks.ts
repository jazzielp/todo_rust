import { invoke } from "@tauri-apps/api/core";

/** Mirrors `todo_core::Task` as serialized by the Rust backend. */
export interface Task {
  id: string;
  title: string;
  completed: boolean;
}

/** Every command returns the full, updated task list. */
export const tasksApi = {
  list: () => invoke<Task[]>("list_tasks"),
  add: (title: string) => invoke<Task[]>("add_task", { title }),
  toggle: (id: string) => invoke<Task[]>("toggle_task", { id }),
  rename: (id: string, title: string) =>
    invoke<Task[]>("rename_task", { id, title }),
  remove: (id: string) => invoke<Task[]>("delete_task", { id }),
  clearCompleted: () => invoke<Task[]>("clear_completed"),
};

/** Backend errors arrive as plain strings; anything else is unexpected. */
export function errorMessage(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return "Unexpected error";
}
