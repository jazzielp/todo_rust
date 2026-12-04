import { useCallback, useEffect, useState } from "react";
import { errorMessage, tasksApi, type Task } from "../../api/tasks";
import { applyFilter, type Filter } from "./filter";
import { TaskFilter } from "./components/TaskFilter";
import { TaskInput } from "./components/TaskInput";
import { TaskList } from "./components/TaskList";

/** Owns UI state and talks to the backend; renders only presentational components. */
export function TodoContainer() {
  const [tasks, setTasks] = useState<Task[]>([]);
  const [filter, setFilter] = useState<Filter>("all");
  const [error, setError] = useState<string | null>(null);

  const run = useCallback(async (action: () => Promise<Task[]>) => {
    try {
      setTasks(await action());
      setError(null);
      return true;
    } catch (err) {
      setError(errorMessage(err));
      return false;
    }
  }, []);

  useEffect(() => {
    void run(tasksApi.list);
  }, [run]);

  const activeCount = tasks.filter((task) => !task.completed).length;
  const hasCompleted = tasks.length > activeCount;

  return (
    <main className="todo">
      <h1 className="todo__title">Todo Rust</h1>
      <TaskInput onAdd={(title) => run(() => tasksApi.add(title))} />
      {error && (
        <p className="todo__error" role="alert">
          {error}
        </p>
      )}
      <TaskList
        tasks={applyFilter(tasks, filter)}
        onToggle={(id) => run(() => tasksApi.toggle(id))}
        onRename={(id, title) => run(() => tasksApi.rename(id, title))}
        onDelete={(id) => run(() => tasksApi.remove(id))}
      />
      {tasks.length > 0 && (
        <TaskFilter
          filter={filter}
          activeCount={activeCount}
          hasCompleted={hasCompleted}
          onFilterChange={setFilter}
          onClearCompleted={() => run(tasksApi.clearCompleted)}
        />
      )}
    </main>
  );
}
